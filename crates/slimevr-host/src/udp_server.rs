use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use slimevr_domain::{
    CaptureTime, ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, MonoTime, Point,
    PoseTime, RawSample, SessionId, TrackerHardwareMeta, TrackerIdentity, Vector,
};
use slimevr_protocol::udp::{self, Handshake, Packet, SensorStatus, ServerPacket};

use crate::runtime::Control;
use crate::{IngressError, IngressPort, TelemetrySample, TelemetryTopic};

const IO_TIMEOUT: Duration = Duration::from_millis(20);
const PING_INTERVAL: Duration = Duration::from_secs(1);
const SENSOR_CONFIG_MAGNETOMETER: u16 = 1;
const UDP_BUFFER_LEN: usize = 65_536;

pub(super) fn bind(port: u16, loopback_only: bool) -> io::Result<UdpSocket> {
    let host = if loopback_only {
        Ipv4Addr::LOCALHOST
    } else {
        Ipv4Addr::UNSPECIFIED
    };
    let socket = UdpSocket::bind((host, port))?;
    socket.set_read_timeout(Some(IO_TIMEOUT))?;
    Ok(socket)
}

pub(super) fn run(
    socket: UdpSocket,
    ingress: IngressPort,
    control: &Control,
    forgotten: std::sync::mpsc::Receiver<Box<str>>,
) -> io::Result<()> {
    let mut server = TrackerListener {
        socket,
        ingress,
        control,
        peers: HashMap::new(),
        response: Vec::with_capacity(16),
        next_ping_due: None,
        last_mag_gen: 0,
        mag_dirty: false,
        next_mag_retry_due: None,
        pending_mag_sends: Vec::new(),
    };
    let mut buffer = vec![0; UDP_BUFFER_LEN];
    while !control.is_stopping() {
        let incoming = server.socket.recv_from(&mut buffer);
        for id in forgotten.try_iter() {
            if server.forget(&id).is_err() {
                return Ok(());
            }
        }
        let now = match incoming {
            Ok((len, from)) => {
                let captured_at = server.ingress.now();
                if let Ok(frame) = udp::decode(&buffer[..len])
                    && server
                        .receive(from, captured_at, frame.packet_number, frame.packet)
                        .is_err()
                {
                    break;
                }
                captured_at.0
            }
            Err(error) if transient(&error) || error.kind() == io::ErrorKind::ConnectionReset => {
                server.ingress.now().0
            }
            Err(error) => return Err(error),
        };
        if server.next_ping_due.is_some_and(|due| now >= due) {
            server.poll_pings(now);
        }
        if server.mag_dirty
            || server.control.persisted_gen() != server.last_mag_gen
            || server.next_mag_retry_due.is_some_and(|due| now >= due)
        {
            server.poll_mag_config(now);
        }
    }
    Ok(())
}

pub(super) fn transient(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
    )
}

struct TrackerListener<'a> {
    socket: UdpSocket,
    ingress: IngressPort,
    control: &'a Control,
    peers: HashMap<SocketAddr, Peer>,
    response: Vec<u8>,
    next_ping_due: Option<MonoTime>,
    last_mag_gen: u64,
    mag_dirty: bool,
    next_mag_retry_due: Option<MonoTime>,
    pending_mag_sends: Vec<(SocketAddr, u8, bool)>,
}

impl TrackerListener<'_> {
    fn poll_pings(&mut self, now: MonoTime) {
        let mut earliest_next: Option<MonoTime> = None;
        for (&addr, peer) in &mut self.peers {
            let due_at = match peer.last_ping_sent {
                None => now,
                Some(last) => MonoTime::from_elapsed(last.as_duration() + PING_INTERVAL),
            };
            if now >= due_at {
                peer.ping_counter = peer.ping_counter.wrapping_add(1);
                let [hi, lo] = peer.ping_counter.to_be_bytes();
                let token = u32::from_be_bytes([0x53, 0x56, hi, lo]);
                peer.last_ping_sent = Some(now);
                peer.pending_ping = Some((token, now));
                self.response.clear();
                udp::encode(ServerPacket::PingPong(token), &mut self.response);
                let _ = self.socket.send_to(&self.response, addr);
                let next = MonoTime::from_elapsed(now.as_duration() + PING_INTERVAL);
                earliest_next = Some(earliest_next.map_or(next, |cur| cur.min(next)));
            } else {
                earliest_next = Some(earliest_next.map_or(due_at, |cur| cur.min(due_at)));
            }
        }
        self.next_ping_due = earliest_next;
    }

    fn poll_mag_config(&mut self, now: MonoTime) {
        self.pending_mag_sends.clear();
        if !self
            .peers
            .values()
            .any(|peer| peer.sensors.values().any(|data| data.has_mag))
        {
            self.last_mag_gen = self.control.persisted_gen();
            self.mag_dirty = false;
            self.next_mag_retry_due = None;
            return;
        }
        let mut earliest_retry: Option<MonoTime> = None;
        let peers = &mut self.peers;
        let pending_mag_sends = &mut self.pending_mag_sends;
        let persisted_gen = self.control.with_wifi_devices(|devices, global_mag, persisted_gen| {
            for (&addr, peer) in peers.iter_mut() {
                for (&sensor, data) in &mut peer.sensors {
                    if !data.has_mag {
                        continue;
                    }
                    let desired = devices
                        .trackers
                        .get(data.tracker_key.as_ref())
                        .and_then(|tracker| tracker.mag_enabled)
                        .unwrap_or(global_mag);
                    if data.mag_enabled == desired {
                        data.pending_mag_config = None;
                        data.last_mag_config_sent = None;
                        continue;
                    }
                    let due = match data.last_mag_config_sent {
                        None => true,
                        Some((sent_val, sent_at)) => {
                            sent_val != desired
                                || now.checked_since(sent_at).is_some_and(|dt| dt >= PING_INTERVAL)
                        }
                    };
                    let retry_at = if due {
                        data.pending_mag_config = Some(desired);
                        data.last_mag_config_sent = Some((desired, now));
                        pending_mag_sends.push((addr, sensor, desired));
                        MonoTime::from_elapsed(now.as_duration() + PING_INTERVAL)
                    } else {
                        let (_, sent_at) = data
                            .last_mag_config_sent
                            .expect("non-due mag config always has last_mag_config_sent");
                        MonoTime::from_elapsed(sent_at.as_duration() + PING_INTERVAL)
                    };
                    earliest_retry = Some(earliest_retry.map_or(retry_at, |cur| cur.min(retry_at)));
                }
            }
            persisted_gen
        });
        for &(addr, sensor, desired) in &self.pending_mag_sends {
            self.response.clear();
            udp::encode(
                ServerPacket::SetConfigFlag {
                    sensor,
                    config: SENSOR_CONFIG_MAGNETOMETER,
                    enabled: desired,
                },
                &mut self.response,
            );
            let _ = self.socket.send_to(&self.response, addr);
        }
        self.last_mag_gen = persisted_gen;
        self.mag_dirty = false;
        self.next_mag_retry_due = earliest_retry;
    }

    fn forget(&mut self, id: &str) -> Result<(), IngressError> {
        self.control.remove_udp_peer(id);
        self.control.clear_pending_wifi(id);
        let addr = self
            .peers
            .iter()
            .find_map(|(addr, peer)| peer.id.eq_ignore_ascii_case(id).then_some(*addr));
        if let Some(peer) = addr.and_then(|addr| self.peers.remove(&addr)) {
            if self.peers.is_empty() {
                self.next_ping_due = None;
                self.next_mag_retry_due = None;
            }
            self.control.logs().info(
                "udp",
                format!("Forgot Wi-Fi tracker {} ({})", peer.id, addr.unwrap()),
            );
            // Registration for another sensor can already be in flight when the world forgets it.
            for &sensor in peer.sensors.keys() {
                self.ingress.push_lifecycle(IngressEvent::TrackerUnpaired {
                    channel: peer.channel(sensor),
                })?;
            }
            self.ingress.push_lifecycle(IngressEvent::SessionClosed {
                session: peer.session,
            })?;
        }
        Ok(())
    }

    fn receive(
        &mut self,
        from: SocketAddr,
        at: CaptureTime,
        seq: u64,
        packet: Packet<'_>,
    ) -> Result<(), IngressError> {
        self.response.clear();
        if let Packet::Handshake(handshake) = packet {
            self.handshake(from, at, handshake)?;
        } else if let Some(peer) = self.peers.get_mut(&from) {
            if seq != 0 && seq <= peer.last_sequence {
                return Ok(());
            }
            if seq != 0 {
                peer.last_sequence = seq;
            }
            self.control.touch_udp_peer(&peer.id, from.ip());
            if peer.receive(at, packet, &self.ingress, &mut self.response)? {
                self.mag_dirty = true;
            }
        } else if matches!(packet, Packet::Heartbeat) {
            udp::encode(ServerPacket::Heartbeat, &mut self.response);
        } else if let Packet::PingPong(id) = packet {
            udp::encode(ServerPacket::PingPong(id), &mut self.response);
        }
        if !self.response.is_empty() {
            let _ = self.socket.send_to(&self.response, from);
        }
        Ok(())
    }

    fn handshake(
        &mut self,
        from: SocketAddr,
        at: CaptureTime,
        handshake: Handshake<'_>,
    ) -> Result<(), IngressError> {
        let id = if let Some([a, b, c, d, e, f]) = handshake.mac.filter(|mac| *mac != [0; 6]) {
            format!("{a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{f:02X}")
        } else {
            from.ip().to_string()
        };
        let same_device = self
            .peers
            .get(&from)
            .filter(|peer| peer.id.as_ref() == id)
            .map(|_| from)
            .or_else(|| {
                self.peers
                    .iter()
                    .find_map(|(&addr, peer)| (peer.id.as_ref() == id).then_some(addr))
            });
        if self
            .peers
            .get(&from)
            .is_some_and(|peer| peer.id.as_ref() != id)
            && let Some(peer) = self.peers.remove(&from)
        {
            self.control.remove_udp_peer(&peer.id);
            self.ingress.push_lifecycle(IngressEvent::SessionClosed {
                session: peer.session,
            })?;
        }
        if same_device.is_none() && !self.control.wifi_device_allowed(&id) {
            self.control.record_pending_wifi(&id, handshake.mac, from);
            self.ingress.publish_telemetry(
                TelemetryTopic::WifiDiscovery,
                TelemetrySample::WifiDeviceDiscovered {
                    t_ms: at.0.as_duration().as_secs_f64() * 1000.0,
                    mac: handshake.mac,
                    remote: from,
                },
            );
            return Ok(());
        }
        if let Some(old) = same_device.filter(|&addr| addr != from)
            && let Some(peer) = self.peers.remove(&old)
        {
            self.ingress.push_lifecycle(IngressEvent::SessionClosed {
                session: peer.session,
            })?;
        }
        self.control.clear_pending_wifi(&id);
        self.control.record_udp_peer_handshake(&id, from.ip());
        let now = self.ingress.now().0;
        let peer = match self.peers.entry(from) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                self.control
                    .logs()
                    .info("udp", format!("Connected Wi-Fi tracker {id} from {from}"));
                let first_due = MonoTime::from_elapsed(now.as_duration() + PING_INTERVAL);
                self.next_ping_due = Some(self.next_ping_due.map_or(first_due, |cur| cur.min(first_due)));
                entry.insert(Peer {
                    session: self.ingress.open_session()?,
                    id: id.into_boxed_str(),
                    firmware: "".into(),
                    protocol_version: 0,
                    imu_type: 0,
                    board_type: 0,
                    mcu_type: 0,
                    last_sequence: 0,
                    last_ping_sent: Some(now),
                    pending_ping: None,
                    ping_counter: 0,
                    sensors: HashMap::new(),
                })
            }
        };
        let imu_type = handshake
            .imu_type
            .and_then(|imu| u16::try_from(imu).ok())
            .unwrap_or(0);
        let board_type = handshake.board_type.unwrap_or(0);
        let mcu_type = handshake.mcu_type.unwrap_or(0);
        let firmware = handshake.firmware.unwrap_or("");
        let changed = peer.protocol_version != handshake.protocol_version
            || peer.imu_type != imu_type
            || peer.board_type != board_type
            || peer.mcu_type != mcu_type
            || &*peer.firmware != firmware;
        peer.protocol_version = handshake.protocol_version;
        peer.imu_type = imu_type;
        peer.board_type = board_type;
        peer.mcu_type = mcu_type;
        if &*peer.firmware != firmware {
            peer.firmware = firmware.into();
        }
        if changed {
            for (&sensor, data) in &peer.sensors {
                peer.report_sensor(
                    sensor,
                    data.imu_type,
                    data.has_mag,
                    data.mag_enabled,
                    &self.ingress,
                )?;
            }
        }
        peer.last_sequence = 0;
        if peer.sensors.values().any(|data| data.has_mag) {
            self.mag_dirty = true;
        }
        if peer.protocol_version < 9
            && peer.register(0, None, None, &self.ingress)?
        {
            self.mag_dirty = true;
        }
        udp::encode(ServerPacket::Handshake, &mut self.response);
        Ok(())
    }
}

#[derive(Default)]
struct SensorTelemetry {
    tracker_key: Box<str>,
    imu_type: Option<u8>,
    has_mag: bool,
    mag_enabled: bool,
    pending_mag_config: Option<bool>,
    last_mag_config_sent: Option<(bool, MonoTime)>,
    battery_pct: Option<f32>,
    volts: Option<f32>,
    temp_c: Option<f32>,
    rssi_dbm: Option<i8>,
}

struct Peer {
    session: SessionId,
    id: Box<str>,
    firmware: Box<str>,
    protocol_version: u32,
    imu_type: u16,
    board_type: u16,
    mcu_type: u16,
    last_sequence: u64,
    last_ping_sent: Option<MonoTime>,
    pending_ping: Option<(u32, MonoTime)>,
    ping_counter: u16,
    sensors: HashMap<u8, SensorTelemetry>,
}

impl Peer {
    fn channel(&self, sensor: u8) -> LiveChannel {
        LiveChannel {
            session: self.session,
            channel: ChannelIndex(u16::from(sensor)),
        }
    }

    fn register(
        &mut self,
        sensor: u8,
        imu_type: Option<u8>,
        mag: Option<(bool, bool)>,
        ingress: &IngressPort,
    ) -> Result<bool, IngressError> {
        use std::collections::hash_map::Entry;
        let mut mag_dirty = false;
        let (report_imu, has_mag, mag_enabled) = match self.sensors.entry(sensor) {
            Entry::Occupied(mut row) => {
                let entry = row.get_mut();
                let mut changed = false;
                if let Some(imu) = imu_type
                    && entry.imu_type != Some(imu)
                {
                    entry.imu_type = Some(imu);
                    changed = true;
                }
                if let Some((has_mag, mag_enabled)) = mag
                    && (entry.has_mag != has_mag || entry.mag_enabled != mag_enabled)
                {
                    entry.has_mag = has_mag;
                    entry.mag_enabled = mag_enabled;
                    if entry.pending_mag_config == Some(mag_enabled) {
                        entry.pending_mag_config = None;
                        entry.last_mag_config_sent = None;
                    }
                    mag_dirty = has_mag;
                    changed = true;
                }
                if !changed {
                    return Ok(false);
                }
                (entry.imu_type, entry.has_mag, entry.mag_enabled)
            }
            Entry::Vacant(row) => {
                let (has_mag, mag_enabled) = mag.unwrap_or((false, false));
                let entry = row.insert(SensorTelemetry {
                    tracker_key: format!("udp:{}:{sensor}", self.id).into_boxed_str(),
                    imu_type,
                    has_mag,
                    mag_enabled,
                    ..SensorTelemetry::default()
                });
                mag_dirty = entry.has_mag;
                (entry.imu_type, entry.has_mag, entry.mag_enabled)
            }
        };
        self.report_sensor(sensor, report_imu, has_mag, mag_enabled, ingress)?;
        Ok(mag_dirty)
    }

    fn report_sensor(
        &self,
        sensor: u8,
        imu_type: Option<u8>,
        has_mag: bool,
        mag_enabled: bool,
        ingress: &IngressPort,
    ) -> Result<(), IngressError> {
        ingress.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: self.channel(sensor),
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: self.id.clone(),
                sensor_index: sensor,
            }),
            meta: TrackerHardwareMeta {
                imu_type: imu_type.map_or(self.imu_type, u16::from),
                board_type: self.board_type,
                mcu_type: self.mcu_type,
                manufacturer: Some(
                    if matches!(self.board_type, 1 | 2 | 9 | 22 | 25 | 26) {
                        "SlimeVR"
                    } else {
                        "SlimeVR Wi-Fi"
                    }
                    .into(),
                ),
                firmware: self.firmware.clone(),
                protocol_version: (self.protocol_version != 0).then_some(self.protocol_version),
                has_mag,
                mag_enabled,
                ..TrackerHardwareMeta::default()
            },
        })
    }

    fn receive(
        &mut self,
        at: CaptureTime,
        packet: Packet<'_>,
        ingress: &IngressPort,
        response: &mut Vec<u8>,
    ) -> Result<bool, IngressError> {
        let mut mag_dirty = false;
        match packet {
            Packet::Heartbeat => {
                for (&sensor, data) in &self.sensors {
                    data.publish(self.session, sensor, at, ingress)?;
                }
                udp::encode(ServerPacket::Heartbeat, response);
            }
            Packet::PingPong(id) => {
                if let Some((expected, sent_at)) = self.pending_ping
                    && expected == id
                {
                    self.pending_ping = None;
                    let rtt_ms = at
                        .0
                        .checked_since(sent_at)
                        .unwrap_or_default()
                        .as_millis()
                        .min(u128::from(u16::MAX)) as u16;
                    for &sensor in self.sensors.keys() {
                        ingress.push_lifecycle(IngressEvent::PingRtt {
                            channel: self.channel(sensor),
                            captured_at: at,
                            rtt_ms,
                        })?;
                    }
                } else {
                    udp::encode(ServerPacket::PingPong(id), response);
                }
            }
            Packet::FeatureFlags(_) => udp::encode(ServerPacket::FeatureFlags, response),
            Packet::AckConfigChange { sensor, config } => {
                if config == SENSOR_CONFIG_MAGNETOMETER
                    && let Some((imu_type, has_mag, mag_enabled)) =
                        self.sensors.get_mut(&sensor).and_then(|data| {
                            let desired = data.pending_mag_config.take()?;
                            data.last_mag_config_sent = None;
                            data.mag_enabled = desired;
                            Some((data.imu_type, data.has_mag, data.mag_enabled))
                        })
                {
                    self.report_sensor(sensor, imu_type, has_mag, mag_enabled, ingress)?;
                }
            }
            Packet::SensorInfo(info) => {
                if info.status == SensorStatus::Ok {
                    let mag = info.config_flags.map(|raw| {
                        let supported = (raw >> 1) & 1 != 0;
                        let enabled = supported && (raw & 1) != 0;
                        (supported, enabled)
                    });
                    mag_dirty |= self.register(info.sensor, info.imu_type, mag, ingress)?;
                } else if self.sensors.remove(&info.sensor).is_some() {
                    ingress.push_lifecycle(IngressEvent::TrackerUnpaired {
                        channel: self.channel(info.sensor),
                    })?;
                }
                udp::encode(
                    ServerPacket::SensorInfoAck {
                        sensor: info.sensor,
                        status: info.status,
                    },
                    response,
                );
            }
            Packet::Motion(motion) if motion.data_type != Some(2) => {
                self.register(motion.sensor, None, None, ingress)?;
                self.sample(
                    ingress,
                    motion.sensor,
                    RawSample {
                        captured_at: at,
                        pose_time: PoseTime(at.0),
                        rotation: motion.tracking_rotation(),
                        position: None,
                        accel_mps2: motion
                            .corrected_acceleration(self.protocol_version)
                            .map(|[x, y, z]| Vector::new(x, y, z)),
                        mag_ut: None,
                    },
                )?;
            }
            Packet::Position {
                sensor,
                position: [x, y, z],
            } => {
                self.register(sensor, None, None, ingress)?;
                self.sample(
                    ingress,
                    sensor,
                    RawSample {
                        captured_at: at,
                        pose_time: PoseTime(at.0),
                        rotation: None,
                        position: Some(Point::new(x, y, z)),
                        accel_mps2: None,
                        mag_ut: None,
                    },
                )?;
            }
            Packet::Battery { volts, level } => {
                let normalized = if level > 1.0 && level <= 100.0 {
                    level / 100.0
                } else {
                    level.clamp(0.0, 1.0)
                };
                for (&sensor, data) in &mut self.sensors {
                    data.battery_pct = Some(normalized);
                    data.volts = volts;
                    data.publish(self.session, sensor, at, ingress)?;
                }
            }
            Packet::SignalStrength { sensor, dbm } => {
                if let Some(data) = self.sensors.get_mut(&sensor) {
                    data.rssi_dbm = Some(dbm);
                    data.publish(self.session, sensor, at, ingress)?;
                }
            }
            Packet::Temperature { sensor, celsius } => {
                if let Some(data) = self.sensors.get_mut(&sensor) {
                    data.temp_c = Some(celsius);
                    data.publish(self.session, sensor, at, ingress)?;
                }
            }
            Packet::Tap { sensor, tap } => ingress.push_lifecycle(IngressEvent::ButtonAction {
                channel: self.channel(sensor),
                captured_at: at,
                button_id: tap,
            })?,
            Packet::UserAction(button_id) => {
                ingress.push_lifecycle(IngressEvent::ButtonAction {
                    channel: self.channel(0),
                    captured_at: at,
                    button_id,
                })?
            }
            Packet::Serial(text) => ingress.publish_telemetry(
                TelemetryTopic::SerialConsole(self.id.clone()),
                TelemetrySample::Line {
                    t_ms: at.0.as_duration().as_secs_f64() * 1000.0,
                    text: text.into(),
                },
            ),
            Packet::Bundle(bundle) => {
                for packet in bundle.into_iter().map_while(Result::ok) {
                    if !matches!(packet, Packet::Bundle(_)) {
                        mag_dirty |= self.receive(at, packet, ingress, response)?;
                    }
                }
            }
            _ => {}
        }
        Ok(mag_dirty)
    }

    fn sample(
        &self,
        ingress: &IngressPort,
        sensor: u8,
        sample: RawSample,
    ) -> Result<(), IngressError> {
        match ingress.try_push_sample(self.channel(sensor), sample) {
            Err(IngressError::QueueFull) => Ok(()),
            result => result,
        }
    }
}

impl SensorTelemetry {
    fn publish(
        &self,
        session: SessionId,
        sensor: u8,
        captured_at: CaptureTime,
        ingress: &IngressPort,
    ) -> Result<(), IngressError> {
        ingress.push_lifecycle(IngressEvent::Telemetry {
            channel: LiveChannel {
                session,
                channel: ChannelIndex(u16::from(sensor)),
            },
            captured_at,
            battery_pct: self.battery_pct,
            volts: self.volts,
            temp_c: self.temp_c,
            rssi_dbm: self.rssi_dbm,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HostOptions, RunningServer};
    use slimevr_domain::Command;

    #[test]
    fn emits_udp_set_config_flag_when_desired_mag_state_differs() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr_udp_mag_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let control = engine.control().clone();
        let ingress = server.mint_ingress(slimevr_domain::TransportOrigin::Udp);

        let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        tracker_socket
            .set_read_timeout(Some(Duration::from_millis(250)))
            .unwrap();
        let server_socket = bind(0, true).unwrap();
        let server_addr = server_socket.local_addr().unwrap();
        let tracker_addr = tracker_socket.local_addr().unwrap();

        let mut listener = TrackerListener {
            socket: server_socket,
            ingress,
            control: &control,
            peers: HashMap::new(),
            response: Vec::with_capacity(16),
            next_ping_due: None,
            last_mag_gen: 0,
            mag_dirty: false,
            next_mag_retry_due: None,
            pending_mag_sends: Vec::new(),
        };

        // Allow device and register sensor 0 with has_mag=true, mag_enabled=false.
        let mac = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF];
        engine
            .submit_command(Command::AllowWifiDevice {
                mac_or_host: "AA:BB:CC:DD:EE:FF".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        listener
            .receive(
                tracker_addr,
                listener.ingress.now(),
                1,
                Packet::Handshake(Handshake {
                    board_type: Some(1),
                    imu_type: Some(1),
                    mcu_type: Some(1),
                    protocol_version: 20,
                    firmware: Some("0.6.0"),
                    mac: Some(mac),
                }),
            )
            .unwrap();
        listener
            .receive(
                tracker_addr,
                listener.ingress.now(),
                2,
                Packet::SensorInfo(udp::SensorInfo {
                    sensor: 0,
                    status: SensorStatus::Ok,
                    imu_type: Some(1),
                    config_flags: Some(0b10), // has_mag=true, mag_enabled=false
                    completed_rest_calibration: None,
                    tracker_position: None,
                    tracker_data_type: None,
                }),
            )
            .unwrap();
        // Drain handshake + sensor ack packets.
        let mut buf = [0_u8; 256];
        while tracker_socket.recv(&mut buf).is_ok() {}

        // Enable global magnetometer -> poll_mag_config sends SetConfigFlag (packet 25).
        engine
            .submit_command(Command::SetEngineSetting {
                key: "magnetometer".into(),
                json: "true".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        listener.poll_mag_config(listener.ingress.now().0);

        let len = tracker_socket
            .recv(&mut buf)
            .expect("expected UDP SetConfigFlag packet");
        let _ = server_addr;
        // Packet 25 header: [0, 0, 0, 25] + 8-byte seq + [sensor=0, cfg_hi=0, cfg_lo=1, enabled=1]
        assert_eq!(&buf[..4], &[0, 0, 0, 25]);
        assert_eq!(&buf[12..len], &[0, 0, 1, 1]);

        // AckConfigChange confirms mag_enabled=true and stops further SetConfigFlag sends.
        listener
            .receive(
                tracker_addr,
                listener.ingress.now(),
                3,
                Packet::AckConfigChange {
                    sensor: 0,
                    config: SENSOR_CONFIG_MAGNETOMETER,
                },
            )
            .unwrap();
        listener.poll_mag_config(listener.ingress.now().0);
        assert!(tracker_socket.recv(&mut buf).is_err());

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
