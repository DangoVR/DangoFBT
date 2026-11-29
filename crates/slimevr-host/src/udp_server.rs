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
const UDP_BUFFER_LEN: usize = 65_536;

pub(super) fn bind(port: u16) -> io::Result<UdpSocket> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port))?;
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
    };
    let mut buffer = vec![0; UDP_BUFFER_LEN];
    while !control.is_stopping() {
        let incoming = server.socket.recv_from(&mut buffer);
        for id in forgotten.try_iter() {
            if server.forget(&id).is_err() {
                return Ok(());
            }
        }
        match incoming {
            Ok((len, from)) => {
                let captured_at = server.ingress.now();
                let Ok(frame) = udp::decode(&buffer[..len]) else {
                    continue;
                };
                if server
                    .receive(from, captured_at, frame.packet_number, frame.packet)
                    .is_err()
                {
                    break;
                }
            }
            Err(error) if transient(&error) || error.kind() == io::ErrorKind::ConnectionReset => {}
            Err(error) => return Err(error),
        }
        server.poll_pings();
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
}

impl TrackerListener<'_> {
    fn poll_pings(&mut self) {
        let now = self.ingress.now().0;
        for (&addr, peer) in &mut self.peers {
            let due = peer
                .last_ping_sent
                .is_none_or(|last| now.checked_since(last).is_some_and(|dt| dt >= PING_INTERVAL));
            if !due {
                continue;
            }
            peer.ping_counter = peer.ping_counter.wrapping_add(1);
            let [hi, lo] = peer.ping_counter.to_be_bytes();
            let token = u32::from_be_bytes([0x53, 0x56, hi, lo]);
            peer.last_ping_sent = Some(now);
            peer.pending_ping = Some((token, now));
            self.response.clear();
            udp::encode(ServerPacket::PingPong(token), &mut self.response);
            let _ = self.socket.send_to(&self.response, addr);
        }
    }

    fn forget(&mut self, id: &str) -> Result<(), IngressError> {
        self.control.remove_udp_peer(id);
        self.control.clear_pending_wifi(id);
        let addr = self
            .peers
            .iter()
            .find_map(|(addr, peer)| peer.id.eq_ignore_ascii_case(id).then_some(*addr));
        if let Some(peer) = addr.and_then(|addr| self.peers.remove(&addr)) {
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
            peer.receive(at, packet, &self.ingress, &mut self.response)?;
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
        self.control.record_udp_peer(&id, from.ip());
        let peer = match self.peers.entry(from) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                self.control
                    .logs()
                    .info("udp", format!("Connected Wi-Fi tracker {id} from {from}"));
                entry.insert(Peer {
                    session: self.ingress.open_session()?,
                    id: id.into_boxed_str(),
                    firmware: "".into(),
                    protocol_version: 0,
                    imu_type: 0,
                    board_type: 0,
                    mcu_type: 0,
                    last_sequence: 0,
                    last_ping_sent: Some(self.ingress.now().0),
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
        if peer.protocol_version < 9 {
            peer.register(0, None, None, &self.ingress)?;
        }
        udp::encode(ServerPacket::Handshake, &mut self.response);
        Ok(())
    }
}

#[derive(Default)]
struct SensorTelemetry {
    imu_type: Option<u8>,
    has_mag: bool,
    mag_enabled: bool,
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
    ) -> Result<(), IngressError> {
        use std::collections::hash_map::Entry;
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
                    changed = true;
                }
                if !changed {
                    return Ok(());
                }
                (entry.imu_type, entry.has_mag, entry.mag_enabled)
            }
            Entry::Vacant(row) => {
                let (has_mag, mag_enabled) = mag.unwrap_or((false, false));
                let entry = row.insert(SensorTelemetry {
                    imu_type,
                    has_mag,
                    mag_enabled,
                    ..SensorTelemetry::default()
                });
                (entry.imu_type, entry.has_mag, entry.mag_enabled)
            }
        };
        self.report_sensor(sensor, report_imu, has_mag, mag_enabled, ingress)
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
    ) -> Result<(), IngressError> {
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
            Packet::SensorInfo(info) => {
                if info.status == SensorStatus::Ok {
                    let mag = info.config_flags.map(|raw| {
                        let supported = (raw >> 1) & 1 != 0;
                        let enabled = supported && (raw & 1) != 0;
                        (supported, enabled)
                    });
                    self.register(info.sensor, info.imu_type, mag, ingress)?;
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
                        self.receive(at, packet, ingress, response)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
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
