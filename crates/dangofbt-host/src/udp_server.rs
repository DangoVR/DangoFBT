use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Bone, CaptureTime, ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel,
    MonoTime, Point, PoseTime, RawSample, SessionId, TrackerHardwareMeta, TrackerIdentity,
    TrackerStatus, Vector,
};
use dangofbt_protocol::udp::{self, Handshake, Packet, SensorStatus, ServerPacket};

use crate::runtime::Control;
use crate::{IngressError, IngressPort, TelemetrySample, TelemetryTopic};

const IO_TIMEOUT: Duration = Duration::from_millis(20);
const PING_INTERVAL: Duration = Duration::from_secs(1);
const REBIND_BACKOFF: Duration = Duration::from_secs(2);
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
    let bound_port = socket.local_addr()?.port();
    let mut server = TrackerListener {
        socket: Some(socket),
        bound_port: Some(bound_port),
        rebind_retry: None,
        last_bind_failed_port: None,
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
        let incoming = if let Some(socket) = server.socket.as_ref() {
            Some(socket.recv_from(&mut buffer))
        } else {
            control.wait_stopping(IO_TIMEOUT);
            None
        };
        for id in forgotten.try_iter() {
            if server.forget(&id).is_err() {
                return Ok(());
            }
        }
        let now = match incoming {
            Some(Ok((len, from))) => {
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
            Some(Err(error))
                if transient(&error) || error.kind() == io::ErrorKind::ConnectionReset =>
            {
                server.ingress.now().0
            }
            Some(Err(error)) => return Err(error),
            None => server.ingress.now().0,
        };
        if server.expire_stale_peers(now).is_err() {
            break;
        }
        if !control.is_stopping() && server.rebind_if_needed(now).is_err() {
            break;
        }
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
    socket: Option<UdpSocket>,
    bound_port: Option<u16>,
    rebind_retry: Option<(u16, MonoTime)>,
    last_bind_failed_port: Option<u16>,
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
    fn expire_stale_peers(&mut self, now: MonoTime) -> Result<(), IngressError> {
        if self.peers.is_empty() {
            return Ok(());
        }
        let disconnect_after = self.control.udp_disconnect_after();
        let mut expired = Vec::new();
        for (&addr, peer) in &self.peers {
            if now.checked_since(peer.last_packet) >= Some(disconnect_after) {
                expired.push(addr);
            }
        }
        if expired.is_empty() {
            return Ok(());
        }
        for addr in expired {
            if let Some(peer) = self.peers.remove(&addr) {
                self.control.remove_udp_peer(&peer.id);
                self.control.logs().info(
                    "udp",
                    format!("Expired stale Wi-Fi tracker {} ({addr})", peer.id),
                );
                self.ingress.push_lifecycle(IngressEvent::SessionClosed {
                    session: peer.session,
                })?;
            }
        }
        if self.peers.is_empty() {
            self.next_ping_due = None;
            self.next_mag_retry_due = None;
        }
        Ok(())
    }

    fn close_all_peers(&mut self) -> Result<(), IngressError> {
        if self.peers.is_empty() {
            return Ok(());
        }
        for (_, peer) in self.peers.drain() {
            self.control.remove_udp_peer(&peer.id);
            self.ingress.push_lifecycle(IngressEvent::SessionClosed {
                session: peer.session,
            })?;
        }
        self.next_ping_due = None;
        self.next_mag_retry_due = None;
        Ok(())
    }

    fn rebind_if_needed(&mut self, now: MonoTime) -> Result<(), IngressError> {
        if self.control.udp_port_pinned() {
            return Ok(());
        }
        let desired_port = self.control.desired_udp_port();
        if self.bound_port == Some(desired_port) {
            return Ok(());
        }
        if let Some((retry_port, retry_at)) = self.rebind_retry {
            if retry_port == desired_port && now < retry_at {
                return Ok(());
            }
            if retry_port != desired_port {
                self.last_bind_failed_port = None;
            }
        }
        self.close_all_peers()?;
        self.socket = None;
        self.bound_port = None;
        match bind(desired_port, self.control.bind_loopback_only()) {
            Ok(new_socket) => {
                let actual_port = new_socket
                    .local_addr()
                    .map_or(desired_port, |addr| addr.port());
                self.socket = Some(new_socket);
                self.bound_port = Some(actual_port);
                self.rebind_retry = None;
                self.last_bind_failed_port = None;
                self.control.logs().info(
                    "udp",
                    format!("Rebound Wi-Fi tracker UDP listener to port {actual_port}"),
                );
            }
            Err(error) => {
                if self.last_bind_failed_port != Some(desired_port) {
                    self.control.logs().error(
                        "udp",
                        format!("Failed to bind Wi-Fi tracker UDP port {desired_port}: {error}"),
                    );
                    self.last_bind_failed_port = Some(desired_port);
                }
                self.rebind_retry = Some((
                    desired_port,
                    MonoTime::from_elapsed(now.as_duration() + REBIND_BACKOFF),
                ));
            }
        }
        Ok(())
    }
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
                if let Some(socket) = &self.socket {
                    let _ = socket.send_to(&self.response, addr);
                }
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
        let persisted_gen = self
            .control
            .with_wifi_devices(|devices, global_mag, persisted_gen| {
                for (&addr, peer) in peers.iter_mut() {
                    for (&sensor, data) in &mut peer.sensors {
                        if !data.has_mag {
                            continue;
                        }
                        let desired = if !global_mag {
                            false
                        } else {
                            devices
                                .trackers
                                .get(data.tracker_key.as_ref())
                                .and_then(|tracker| tracker.mag_enabled)
                                .unwrap_or(true)
                        };
                        if data.mag_enabled == desired {
                            data.pending_mag_config = None;
                            data.last_mag_config_sent = None;
                            continue;
                        }
                        let due = match data.last_mag_config_sent {
                            None => true,
                            Some((sent_val, sent_at)) => {
                                sent_val != desired
                                    || now
                                        .checked_since(sent_at)
                                        .is_some_and(|dt| dt >= PING_INTERVAL)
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
                        earliest_retry =
                            Some(earliest_retry.map_or(retry_at, |cur| cur.min(retry_at)));
                    }
                }
                persisted_gen
            });
        if let Some(socket) = &self.socket {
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
                let _ = socket.send_to(&self.response, addr);
            }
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
        if let Packet::Bundle(bundle) = packet {
            let has_handshake = bundle
                .into_iter()
                .any(|member| matches!(member, Ok(Packet::Handshake(_))));
            let mut loss_to_report: Option<u32> = None;
            if !has_handshake
                && seq != 0
                && let Some(peer) = self.peers.get_mut(&from)
            {
                let lost = packets_lost_between(peer.last_sequence, seq);
                let duplicate = peer.last_sequence.is_some_and(|prev| seq <= prev);
                peer.last_sequence = Some(peer.last_sequence.map_or(seq, |prev| prev.max(seq)));
                if duplicate {
                    peer.report_packet_loss(at, 1, 0, &self.ingress)?;
                    return Ok(());
                }
                loss_to_report = Some(lost);
            }
            for member in bundle.into_iter().map_while(Result::ok) {
                if !matches!(member, Packet::Bundle(_)) {
                    self.receive(from, at, 0, member)?;
                }
            }
            if let Some(lost) = loss_to_report
                && let Some(peer) = self.peers.get(&from)
            {
                peer.report_packet_loss(at, 1, lost, &self.ingress)?;
            }
            return Ok(());
        }
        self.response.clear();
        if let Packet::Handshake(handshake) = packet {
            self.handshake(from, at, handshake)?;
        } else if let Some(peer) = self.peers.get_mut(&from) {
            let mut loss_to_report: Option<u32> = None;
            if seq != 0 {
                let lost = packets_lost_between(peer.last_sequence, seq);
                let duplicate = peer.last_sequence.is_some_and(|prev| seq <= prev);
                peer.last_sequence = Some(peer.last_sequence.map_or(seq, |prev| prev.max(seq)));
                if duplicate {
                    peer.report_packet_loss(at, 1, 0, &self.ingress)?;
                    return Ok(());
                }
                loss_to_report = Some(lost);
            }
            peer.last_packet = at.0;
            self.control.touch_udp_peer(&peer.id, from.ip());
            if peer.receive(at, packet, &self.ingress, &mut self.response)? {
                self.mag_dirty = true;
            }
            if let Some(lost) = loss_to_report {
                peer.report_packet_loss(at, 1, lost, &self.ingress)?;
            }
        } else if matches!(packet, Packet::Heartbeat) {
            udp::encode(ServerPacket::Heartbeat, &mut self.response);
        } else if let Packet::PingPong(id) = packet {
            udp::encode(ServerPacket::PingPong(id), &mut self.response);
        }
        if !self.response.is_empty()
            && let Some(socket) = &self.socket
        {
            let _ = socket.send_to(&self.response, from);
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
                self.next_ping_due = Some(
                    self.next_ping_due
                        .map_or(first_due, |cur| cur.min(first_due)),
                );
                entry.insert(Peer {
                    session: self.ingress.open_session()?,
                    id: id.into_boxed_str(),
                    firmware: "".into(),
                    protocol_version: 0,
                    imu_type: 0,
                    board_type: 0,
                    mcu_type: 0,
                    last_sequence: None,
                    last_packet: now,
                    last_ping_sent: Some(now),
                    pending_ping: None,
                    ping_counter: 0,
                    sensors: HashMap::new(),
                })
            }
        };
        peer.last_packet = now;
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
            for &sensor in peer.sensors.keys() {
                peer.report_sensor(sensor, &self.ingress)?;
            }
        }
        peer.last_sequence = None;
        if peer.sensors.values().any(|data| data.has_mag) {
            self.mag_dirty = true;
        }
        if peer.protocol_version < 9 && peer.register(0, None, &self.ingress)? {
            self.mag_dirty = true;
        }
        udp::encode(ServerPacket::Handshake, &mut self.response);
        Ok(())
    }
}

// Firmware SensorPosition omits UpperWaist and lists forearms before upper arms.
fn sensor_position(position: u8) -> Option<Bone> {
    match position {
        1..=4 => Bone::from_solarxr_body_part_id(position),
        5..=12 | 17..=50 => Bone::from_solarxr_body_part_id(position + 1),
        13 => Some(Bone::LeftLowerArm),
        14 => Some(Bone::RightLowerArm),
        15 => Some(Bone::LeftUpperArm),
        16 => Some(Bone::RightUpperArm),
        _ => None,
    }
}

#[derive(Default)]
struct SensorTelemetry {
    tracker_key: Box<str>,
    imu_type: Option<u8>,
    intended_role: Option<Bone>,
    has_mag: bool,
    mag_enabled: bool,
    pending_mag_config: Option<bool>,
    last_mag_config_sent: Option<(bool, MonoTime)>,
    battery_pct: Option<f32>,
    volts: Option<f32>,
    temp_c: Option<f32>,
    rssi_dbm: Option<i8>,
}

fn packets_lost_between(last: Option<u64>, num: u64) -> u32 {
    match last {
        None => 0,
        Some(prev) if num <= prev => 0,
        Some(prev) => (num - prev - 1).min(u64::from(u32::MAX)) as u32,
    }
}

struct Peer {
    session: SessionId,
    id: Box<str>,
    firmware: Box<str>,
    protocol_version: u32,
    imu_type: u16,
    board_type: u16,
    mcu_type: u16,
    last_sequence: Option<u64>,
    last_packet: MonoTime,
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

    fn report_packet_loss(
        &self,
        captured_at: CaptureTime,
        received: u32,
        lost: u32,
        ingress: &IngressPort,
    ) -> Result<(), IngressError> {
        for &sensor in self.sensors.keys() {
            ingress.push_lifecycle(IngressEvent::PacketLoss {
                channel: self.channel(sensor),
                captured_at,
                received,
                lost,
            })?;
        }
        Ok(())
    }

    fn register(
        &mut self,
        sensor: u8,
        info: Option<udp::SensorInfo>,
        ingress: &IngressPort,
    ) -> Result<bool, IngressError> {
        use std::collections::hash_map::Entry;
        let imu_type = info.and_then(|info| info.imu_type);
        let intended_role = info
            .filter(|info| info.status == SensorStatus::Ok)
            .and_then(|info| info.tracker_position)
            .and_then(sensor_position);
        let mag = info.and_then(|info| info.config_flags).map(|raw| {
            let supported = (raw >> 1) & 1 != 0;
            (supported, supported && (raw & 1) != 0)
        });
        let mut mag_dirty = false;
        match self.sensors.entry(sensor) {
            Entry::Occupied(mut row) => {
                let entry = row.get_mut();
                let mut changed = false;
                if entry.intended_role.is_none() && intended_role.is_some() {
                    entry.intended_role = intended_role;
                    changed = true;
                }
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
            }
            Entry::Vacant(row) => {
                let (has_mag, mag_enabled) = mag.unwrap_or((false, false));
                let entry = row.insert(SensorTelemetry {
                    tracker_key: format!("udp:{}:{sensor}", self.id).into_boxed_str(),
                    imu_type,
                    intended_role,
                    has_mag,
                    mag_enabled,
                    ..SensorTelemetry::default()
                });
                mag_dirty = entry.has_mag;
            }
        }
        self.report_sensor(sensor, ingress)?;
        Ok(mag_dirty)
    }

    fn report_sensor(&self, sensor: u8, ingress: &IngressPort) -> Result<(), IngressError> {
        let data = &self.sensors[&sensor];
        ingress.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: self.channel(sensor),
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: self.id.clone(),
                sensor_index: sensor,
            }),
            meta: TrackerHardwareMeta {
                imu_type: data.imu_type.map_or(self.imu_type, u16::from),
                intended_role: data.intended_role,
                board_type: self.board_type,
                mcu_type: self.mcu_type,
                manufacturer: Some(
                    if matches!(self.board_type, 1 | 2 | 9 | 22 | 25 | 26) {
                        "SlimeVR"
                    } else {
                        "Wi-Fi Tracker"
                    }
                    .into(),
                ),
                firmware: self.firmware.clone(),
                protocol_version: (self.protocol_version != 0).then_some(self.protocol_version),
                has_mag: data.has_mag,
                mag_enabled: data.mag_enabled,
                ..TrackerHardwareMeta::default()
            },
        })
    }

    fn sensor_info(
        &mut self,
        info: udp::SensorInfo,
        ingress: &IngressPort,
        response: &mut Vec<u8>,
    ) -> Result<bool, IngressError> {
        let mag_dirty = self.register(info.sensor, Some(info), ingress)?;
        let status = match info.status {
            SensorStatus::Ok => TrackerStatus::Active(ActiveStatus::Ok),
            SensorStatus::Error => TrackerStatus::Error,
            SensorStatus::Disconnected => TrackerStatus::Disconnected,
        };
        ingress.push_lifecycle(IngressEvent::TrackerStatusUpdated {
            channel: self.channel(info.sensor),
            status,
            completed_rest_calibration: info.completed_rest_calibration,
        })?;
        udp::encode(
            ServerPacket::SensorInfoAck {
                sensor: info.sensor,
                status: info.status,
            },
            response,
        );
        Ok(mag_dirty)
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
                for &sensor in self.sensors.keys() {
                    SensorTelemetry::publish_fields(
                        self.session,
                        sensor,
                        at,
                        ingress,
                        None,
                        None,
                        None,
                        None,
                    )?;
                }
                udp::encode(ServerPacket::Heartbeat, response);
            }
            Packet::PingPong(id) => {
                if let Some((expected, sent_at)) = self.pending_ping
                    && expected == id
                {
                    self.pending_ping = None;
                    let rtt_ms =
                        at.0.checked_since(sent_at)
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
                    && let Some(data) = self.sensors.get_mut(&sensor)
                    && let Some(desired) = data.pending_mag_config.take()
                {
                    data.last_mag_config_sent = None;
                    data.mag_enabled = desired;
                    self.report_sensor(sensor, ingress)?;
                }
            }
            Packet::SensorInfo(info) => {
                mag_dirty |= self.sensor_info(info, ingress, response)?;
            }
            Packet::Motion(motion) if motion.data_type != Some(2) => {
                self.register(motion.sensor, None, ingress)?;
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
                self.register(sensor, None, ingress)?;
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
                    SensorTelemetry::publish_fields(
                        self.session,
                        sensor,
                        at,
                        ingress,
                        Some(normalized),
                        volts,
                        None,
                        None,
                    )?;
                }
            }
            Packet::SignalStrength { sensor, dbm } => {
                if let Some(data) = self.sensors.get_mut(&sensor) {
                    data.rssi_dbm = Some(dbm);
                    SensorTelemetry::publish_fields(
                        self.session,
                        sensor,
                        at,
                        ingress,
                        None,
                        None,
                        None,
                        Some(dbm),
                    )?;
                }
            }
            Packet::Temperature { sensor, celsius } => {
                if let Some(data) = self.sensors.get_mut(&sensor) {
                    data.temp_c = Some(celsius);
                    SensorTelemetry::publish_fields(
                        self.session,
                        sensor,
                        at,
                        ingress,
                        None,
                        None,
                        Some(celsius),
                        None,
                    )?;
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

#[cfg(test)]
type TestTelemetryFields = (Option<f32>, Option<f32>, Option<f32>, Option<i8>);

#[cfg(test)]
thread_local! {
    static TEST_TELEMETRY_LOG: std::cell::RefCell<Vec<TestTelemetryFields>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

impl SensorTelemetry {
    #[expect(
        clippy::too_many_arguments,
        reason = "only emits fields carried by the triggering UDP packet so cached temperature cannot masquerade as fresh"
    )]
    fn publish_fields(
        session: SessionId,
        sensor: u8,
        captured_at: CaptureTime,
        ingress: &IngressPort,
        battery_pct: Option<f32>,
        volts: Option<f32>,
        temp_c: Option<f32>,
        rssi_dbm: Option<i8>,
    ) -> Result<(), IngressError> {
        #[cfg(test)]
        TEST_TELEMETRY_LOG.with(|log| {
            log.borrow_mut()
                .push((battery_pct, volts, temp_c, rssi_dbm))
        });
        ingress.push_lifecycle(IngressEvent::Telemetry {
            channel: LiveChannel {
                session,
                channel: ChannelIndex(u16::from(sensor)),
            },
            captured_at,
            battery_pct,
            volts,
            temp_c,
            rssi_dbm,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HostOptions, RunningServer};
    use dangofbt_domain::Command;

    #[test]
    fn udp_sensor_position_uses_firmware_numbering() {
        for (position, bone) in [
            (4, Bone::LowerChest),
            (5, Bone::LowerWaist),
            (6, Bone::Hip),
            (13, Bone::LeftLowerArm),
            (14, Bone::RightLowerArm),
            (15, Bone::LeftUpperArm),
            (16, Bone::RightUpperArm),
            (17, Bone::LeftHand),
            (21, Bone::LeftThumbMetacarpal),
            (36, Bone::RightThumbMetacarpal),
            (50, Bone::RightLittleDistal),
        ] {
            assert_eq!(sensor_position(position), Some(bone));
        }
        for invalid in [0, 51, 255] {
            assert_eq!(sensor_position(invalid), None);
        }
    }

    #[test]
    fn emits_udp_set_config_flag_when_desired_mag_state_differs() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_udp_mag_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let control = engine.control().clone();
        let ingress = server.mint_ingress(dangofbt_domain::TransportOrigin::Udp);

        let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        tracker_socket
            .set_read_timeout(Some(Duration::from_millis(250)))
            .unwrap();
        let server_socket = bind(0, true).unwrap();
        let server_addr = server_socket.local_addr().unwrap();
        let tracker_addr = tracker_socket.local_addr().unwrap();

        let mut listener = TrackerListener {
            socket: Some(server_socket),
            bound_port: Some(server_addr.port()),
            rebind_retry: None,
            last_bind_failed_port: None,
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

        // Master-off global magnetometer overrides per-tracker mag_enabled = Some(true).
        engine
            .submit_command(Command::SetTrackerMagnetometer {
                id: "udp:AA:BB:CC:DD:EE:FF:0".into(),
                enabled: true,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit_command(Command::SetEngineSetting {
                key: "magnetometer".into(),
                json: "false".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        listener.poll_mag_config(listener.ingress.now().0);
        let len = tracker_socket
            .recv(&mut buf)
            .expect("expected SetConfigFlag disabling magnetometer when global_mag is false");
        assert_eq!(&buf[..4], &[0, 0, 0, 25]);
        assert_eq!(&buf[12..len], &[0, 0, 1, 0]);

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bundled_handshake_and_sensor_error_keep_peer_and_sensor_registered() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_udp_bundle_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let control = engine.control().clone();
        let ingress = server.mint_ingress(dangofbt_domain::TransportOrigin::Udp);

        let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let server_socket = bind(0, true).unwrap();
        let server_port = server_socket.local_addr().unwrap().port();
        let tracker_addr = tracker_socket.local_addr().unwrap();

        let mut listener = TrackerListener {
            socket: Some(server_socket),
            bound_port: Some(server_port),
            rebind_retry: None,
            last_bind_failed_port: None,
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

        // Bundle containing a Handshake (type 3) and SensorInfo Error (type 15).
        let hs_payload: &[u8] = &[
            0, 0, 0, 3, // type 3 = Handshake
            0, 0, 0, 1, // board
            0, 0, 0, 1, // imu
            0, 0, 0, 1, // mcu
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // legacy imu
            0, 0, 0, 20, // protocol_version
            3, b'0', b'.', b'6', // firmware
            0x11, 0x22, 0x33, 0x44, 0x55, 0x66, // mac
        ];
        let si_payload: &[u8] = &[
            0, 0, 0, 15, // type 15 = SensorInfo
            0,  // sensor 0
            2,  // SensorStatus::Error
            1,  // imu_type
            0, 0, // config_flags
            0, // completed_rest_calibration = false
        ];
        let mut bundle_bytes = Vec::new();
        for member in [hs_payload, si_payload] {
            bundle_bytes.extend_from_slice(&(member.len() as u16).to_be_bytes());
            bundle_bytes.extend_from_slice(member);
        }
        let bundled = udp::decode_payload(100, &bundle_bytes).unwrap();
        let t0 = listener.ingress.now();
        listener.receive(tracker_addr, t0, 1, bundled).unwrap();

        let peer = listener.peers.get(&tracker_addr).unwrap();
        assert_eq!(&*peer.id, "11:22:33:44:55:66");
        assert!(peer.sensors.contains_key(&0));
        assert!(peer.last_packet >= t0.0);

        for (seq, position) in [(2, 255), (3, 24), (4, 17)] {
            let payload = [0, 1, 1, 0, 0, 0, position];
            let packet = udp::decode_payload(15, &payload).unwrap();
            listener
                .receive(tracker_addr, listener.ingress.now(), seq, packet)
                .unwrap();
        }
        let sensor = &listener.peers[&tracker_addr].sensors[&0];
        assert_eq!(sensor.intended_role, Some(Bone::LeftIndexProximal));

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn packets_lost_between_matches_gap_and_duplicate_semantics() {
        assert_eq!(packets_lost_between(None, 1), 0);
        assert_eq!(packets_lost_between(Some(10), 11), 0);
        assert_eq!(packets_lost_between(Some(10), 12), 1);
        assert_eq!(packets_lost_between(Some(10), 20), 9);
        assert_eq!(packets_lost_between(Some(10), 10), 0);
        assert_eq!(packets_lost_between(Some(20), 15), 0);
        assert_eq!(packets_lost_between(Some(5_000), 5_600), 599);
        assert_eq!(packets_lost_between(Some(0), u64::MAX), u32::MAX);
    }

    #[test]
    fn udp_sequence_gap_projects_packet_loss_into_tracker_diagnostics() {
        let dir = std::env::temp_dir().join(format!("dangofbt-udp-loss-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let control = engine.control().clone();
        let ingress = server.mint_ingress(dangofbt_domain::TransportOrigin::Udp);

        let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let server_socket = bind(0, true).unwrap();
        let server_port = server_socket.local_addr().unwrap().port();
        let tracker_addr = tracker_socket.local_addr().unwrap();

        let mut listener = TrackerListener {
            socket: Some(server_socket),
            bound_port: Some(server_port),
            rebind_retry: None,
            last_bind_failed_port: None,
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

        // Handshake (protocol v8 auto-registers sensor 0).
        let hs_payload: &[u8] = &[
            0, 0, 0, 1, // board
            0, 0, 0, 1, // imu
            0, 0, 0, 1, // mcu
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // legacy imu
            0, 0, 0, 8, // protocol_version < 9
            3, b'0', b'.', b'6', // firmware
            0x22, 0x33, 0x44, 0x55, 0x66, 0x77, // mac
        ];
        let hs = udp::decode_payload(3, hs_payload).unwrap();
        let t0 = listener.ingress.now();
        listener.receive(tracker_addr, t0, 1, hs).unwrap();

        // Sequence 10 (first post-handshake packet -> 0 lost), then 15 (4 lost), then late 12 (0 lost).
        listener
            .receive(tracker_addr, listener.ingress.now(), 10, Packet::Heartbeat)
            .unwrap();
        listener
            .receive(tracker_addr, listener.ingress.now(), 15, Packet::Heartbeat)
            .unwrap();
        listener
            .receive(tracker_addr, listener.ingress.now(), 12, Packet::Heartbeat)
            .unwrap();

        // Wait briefly for the runtime thread to project the overview snapshot.
        let mut observed = None;
        for _ in 0..50 {
            let overview = engine.overview_snapshot();
            if let Some(row) = overview.trackers.first()
                && row.total_packets_received == Some(3)
                && row.total_packets_lost == Some(4)
            {
                observed = Some((row.packet_loss_pct, row.packets_received, row.packets_lost));
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let (loss_pct, win_rx, win_lost) = observed.expect("projected UDP packet loss");
        assert_eq!(win_rx, Some(3));
        assert_eq!(win_lost, Some(4));
        let expected = 4.0_f32 / 7.0_f32;
        assert!((loss_pct.unwrap() - expected).abs() < 1e-4);

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn battery_rssi_and_heartbeat_merge_without_reemitting_temperature() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_udp_temp_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let control = engine.control().clone();
        let ingress = server.mint_ingress(dangofbt_domain::TransportOrigin::Udp);

        let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let server_socket = bind(0, true).unwrap();
        let server_port = server_socket.local_addr().unwrap().port();
        let tracker_addr = tracker_socket.local_addr().unwrap();

        let mut listener = TrackerListener {
            socket: Some(server_socket),
            bound_port: Some(server_port),
            rebind_retry: None,
            last_bind_failed_port: None,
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

        let hs_payload: &[u8] = &[
            0, 0, 0, 1, // board
            0, 0, 0, 1, // imu
            0, 0, 0, 1, // mcu
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // legacy imu
            0, 0, 0, 8, // protocol_version < 9
            3, b'0', b'.', b'6', // firmware
            0x22, 0x33, 0x44, 0x55, 0x66, 0x78, // mac
        ];
        let hs = udp::decode_payload(3, hs_payload).unwrap();
        TEST_TELEMETRY_LOG.with(|log| log.borrow_mut().clear());
        listener
            .receive(tracker_addr, listener.ingress.now(), 1, hs)
            .unwrap();
        listener
            .receive(
                tracker_addr,
                listener.ingress.now(),
                2,
                Packet::Temperature {
                    sensor: 0,
                    celsius: 29.5,
                },
            )
            .unwrap();
        listener
            .receive(
                tracker_addr,
                listener.ingress.now(),
                3,
                Packet::Battery {
                    volts: Some(4.0),
                    level: 85.0,
                },
            )
            .unwrap();
        listener
            .receive(
                tracker_addr,
                listener.ingress.now(),
                4,
                Packet::SignalStrength {
                    sensor: 0,
                    dbm: -50,
                },
            )
            .unwrap();
        listener
            .receive(tracker_addr, listener.ingress.now(), 5, Packet::Heartbeat)
            .unwrap();

        let emitted = TEST_TELEMETRY_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()));
        assert_eq!(emitted.len(), 4);
        assert_eq!(emitted[0].2, Some(29.5), "Temperature emits temp_c");
        assert!(
            emitted[1].0.is_some() && emitted[1].2.is_none(),
            "Battery must emit temp_c = None"
        );
        assert_eq!(emitted[2].3, Some(-50));
        assert!(
            emitted[2].2.is_none(),
            "SignalStrength must emit temp_c = None"
        );
        assert!(emitted[3].2.is_none(), "Heartbeat must emit temp_c = None");

        let mut matched = false;
        for _ in 0..50 {
            let overview = engine.overview_snapshot();
            if let Some(row) = overview.trackers.first()
                && row.temp_c == Some(29.5)
                && row.battery_pct.is_some_and(|p| (p - 0.85).abs() < 1e-3)
                && row.rssi_dbm == Some(-50)
            {
                matched = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(matched, "telemetry fields must merge across packets");

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
