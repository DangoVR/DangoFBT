//! SolarXR WebSocket server and pre-bound [`SolarXrWsBridge`] egress worker.

use std::io;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_domain::TransportOrigin;
use dangofbt_host_core::{
    Control, CoreHandle, EgressBridge, EgressContext, HostResult, HttpConnection, IngressPort,
    MAX_HTTP_REQUEST, serve_tcp,
};
use dangofbt_protocol::DESKTOP_IPC_MAX_FRAME_BYTES;

use crate::solarxr_rpc::{DriverPeer, DriverRegistry, PendingReset, Session};

const MAX_PAYLOAD: usize = DESKTOP_IPC_MAX_FRAME_BYTES;
const CONTINUATION: u8 = 0x0;
const BINARY: u8 = 0x2;
const CLOSE: u8 = 0x8;
const PING: u8 = 0x9;
const PONG: u8 = 0xa;
const PROTOCOL_ERROR: u16 = 1002;
const UNSUPPORTED_DATA: u16 = 1003;
const INVALID_PAYLOAD: u16 = 1007;
const TOO_LARGE: u16 = 1009;
const WRITE_FAILED_DRAIN_TIMEOUT: Duration = Duration::from_millis(250);
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Pre-bound SolarXR WebSocket listener implementing [`EgressBridge`].
#[derive(Debug)]
pub struct SolarXrWsBridge {
    name: &'static str,
    listener: TcpListener,
    driver_registry: Arc<DriverRegistry>,
}

impl SolarXrWsBridge {
    /// Wraps a pre-bound TCP `listener` and shared [`DriverRegistry`] as an egress bridge.
    #[must_use]
    pub fn new(
        name: &'static str,
        listener: TcpListener,
        driver_registry: Arc<DriverRegistry>,
    ) -> Self {
        Self {
            name,
            listener,
            driver_registry,
        }
    }
}

impl EgressBridge for SolarXrWsBridge {
    fn name(&self) -> &'static str {
        self.name
    }

    fn spawn(
        self: Box<Self>,
        ctx: EgressContext,
    ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
        let Self {
            name,
            listener,
            driver_registry,
        } = *self;
        let control = Arc::clone(ctx.control());
        let core = ctx.core();
        let driver_ingress = ctx.mint_ingress(TransportOrigin::Driver);
        let worker = thread::Builder::new().name(name.into()).spawn(move || {
            run(listener, &control, &core, driver_ingress, driver_registry).map_err(Into::into)
        })?;
        Ok(Some(worker))
    }
}

/// Accepts and serves SolarXR WebSocket clients on a pre-bound TCP listener until shutdown.
pub fn run(
    listener: TcpListener,
    control: &Control,
    engine: &CoreHandle,
    driver_ingress: IngressPort,
    driver_registry: Arc<DriverRegistry>,
) -> io::Result<()> {
    serve_tcp(
        listener,
        control,
        || true,
        |mut connection| {
            let _ = serve(
                &mut connection,
                engine,
                driver_ingress.clone(),
                Arc::clone(&driver_registry),
            );
        },
    )
}

fn serve(
    connection: &mut HttpConnection<'_>,
    engine: &CoreHandle,
    driver_ingress: IngressPort,
    driver_registry: Arc<DriverRegistry>,
) -> io::Result<()> {
    let peer = connection
        .peer_addr()
        .map_or_else(|_| "unknown".to_owned(), |addr| addr.to_string());
    let mut request = [0; MAX_HTTP_REQUEST];
    let request = connection.read_request(&mut request)?;
    let Some(key) = upgrade_key(request) else {
        return connection.write_all(
            b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        );
    };
    let accept = websocket_accept(key);
    let accept = str::from_utf8(&accept).expect("base64 digest is ASCII");
    let response = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    connection.write_all(response.as_bytes())?;
    let logs = engine.log_buffer();
    logs.info(
        "solarxr-ws",
        format!("SolarXR WebSocket client connected ({peer})"),
    );
    let result = match exchange(connection, engine, driver_ingress, driver_registry) {
        Ok(()) => Ok(()),
        Err(FrameError::Io(error)) => Err(error),
        Err(FrameError::Close(status)) => write_frame(connection, CLOSE, &status.to_be_bytes()),
    };
    match &result {
        Ok(()) => logs.info(
            "solarxr-ws",
            format!("SolarXR WebSocket client disconnected ({peer})"),
        ),
        Err(error) => logs.info(
            "solarxr-ws",
            format!("SolarXR WebSocket client disconnected ({peer}: {error})"),
        ),
    }
    result
}

fn upgrade_key(request: &str) -> Option<&[u8; 24]> {
    let mut lines = request.split("\r\n");
    let mut start = lines.next()?.split_ascii_whitespace();
    let (Some("GET"), Some(target), Some("HTTP/1.1"), None) =
        (start.next(), start.next(), start.next(), start.next())
    else {
        return None;
    };
    if !target.starts_with('/') {
        return None;
    }
    let mut upgrade = false;
    let mut connection = false;
    let mut version = false;
    let mut host = false;
    let mut key = None;
    for line in lines.take_while(|line| !line.is_empty()) {
        let (name, value) = line.split_once(':')?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("upgrade") {
            upgrade |= header_has_token(value, "websocket");
        } else if name.eq_ignore_ascii_case("connection") {
            connection |= header_has_token(value, "upgrade");
        } else if name.eq_ignore_ascii_case("sec-websocket-version") {
            version = value == "13";
        } else if name.eq_ignore_ascii_case("sec-websocket-key") {
            if key.is_some() {
                return None;
            }
            let candidate: &[u8; 24] = value.as_bytes().try_into().ok()?;
            if !candidate.ends_with(b"==")
                || !candidate[..21].iter().all(|byte| BASE64.contains(byte))
                || !matches!(candidate[21], b'A' | b'Q' | b'g' | b'w')
            {
                return None;
            }
            key = Some(candidate);
        } else if name.eq_ignore_ascii_case("host") {
            host = !value.is_empty();
        }
    }
    if upgrade && connection && version && host {
        key
    } else {
        None
    }
}

fn header_has_token(value: &str, token: &str) -> bool {
    value
        .split(',')
        .any(|value| value.trim().eq_ignore_ascii_case(token))
}

fn websocket_accept(key: &[u8; 24]) -> [u8; 28] {
    // The 24-byte encoded nonce and 36-byte RFC 6455 GUID always occupy two SHA-1 blocks.
    let mut input = [0; 128];
    input[..24].copy_from_slice(key);
    input[24..60].copy_from_slice(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    input[60] = 0x80;
    input[120..].copy_from_slice(&(60_u64 * 8).to_be_bytes());
    let mut hash = [
        0x6745_2301_u32,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    for block in input.as_chunks::<64>().0 {
        let mut words = [0_u32; 80];
        for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
            *word = u32::from_be_bytes(*bytes);
        }
        for i in 16..80 {
            words[i] = (words[i - 3] ^ words[i - 8] ^ words[i - 14] ^ words[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = hash;
        for (i, word) in words.into_iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5a82_7999),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let next = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            [a, b, c, d, e] = [next, a, b.rotate_left(30), c, d];
        }
        for (state, next) in hash.iter_mut().zip([a, b, c, d, e]) {
            *state = state.wrapping_add(next);
        }
    }
    let mut output = [b'='; 28];
    let mut digest = [0; 20];
    for (bytes, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(hash) {
        *bytes = word.to_be_bytes();
    }
    for (dst, src) in output
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(digest.chunks(3))
    {
        let a = src[0];
        let b = src[1];
        dst[0] = BASE64[usize::from(a >> 2)];
        dst[1] = BASE64[usize::from(((a & 0b11) << 4) | (b >> 4))];
        let c = src.get(2).copied().unwrap_or(0);
        dst[2] = BASE64[usize::from(((b & 0b1111) << 2) | (c >> 6))];
        if src.len() == 3 {
            dst[3] = BASE64[usize::from(c & 0b11_1111)];
        }
    }
    output
}

struct Header {
    fin: bool,
    opcode: u8,
    len: usize,
}

enum FrameError {
    Io(io::Error),
    Close(u16),
}

impl From<io::Error> for FrameError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn read_header(connection: &mut HttpConnection<'_>) -> Result<Header, FrameError> {
    let mut base = [0; 2];
    connection.read_exact(&mut base)?;
    let [flags, size] = base;
    let opcode = flags & 0xf;
    let fin = flags & 0x80 != 0;
    let indicator = size & 0x7f;
    if flags & 0x70 != 0 || size & 0x80 == 0 || (opcode >= CLOSE && (!fin || indicator > 125)) {
        return Err(FrameError::Close(PROTOCOL_ERROR));
    }
    let len = match indicator {
        126 => {
            let mut extended = [0; 2];
            connection.read_exact(&mut extended)?;
            let len = u16::from_be_bytes(extended);
            if len < 126 {
                return Err(FrameError::Close(PROTOCOL_ERROR));
            }
            u64::from(len)
        }
        127 => {
            let mut extended = [0; 8];
            connection.read_exact(&mut extended)?;
            let len = u64::from_be_bytes(extended);
            if len <= u64::from(u16::MAX) || len >> 63 != 0 {
                return Err(FrameError::Close(PROTOCOL_ERROR));
            }
            len
        }
        len => u64::from(len),
    };
    if len > MAX_PAYLOAD as u64 {
        return Err(FrameError::Close(TOO_LARGE));
    }
    Ok(Header {
        fin,
        opcode,
        len: len as usize,
    })
}

fn is_peer_close(connection: &HttpConnection<'_>, error: &io::Error) -> bool {
    !connection.is_stopping()
        && matches!(
            error.kind(),
            io::ErrorKind::UnexpectedEof
                | io::ErrorKind::ConnectionReset
                | io::ErrorKind::ConnectionAborted
        )
}

fn try_write_frame(
    connection: &mut HttpConnection<'_>,
    opcode: u8,
    payload: &[u8],
    write_failed_at: &mut Option<Instant>,
) -> Result<(), FrameError> {
    if write_failed_at.is_some() {
        return Ok(());
    }
    match write_frame(connection, opcode, payload) {
        Ok(()) => Ok(()),
        Err(error) if connection.is_stopping() => Err(FrameError::Io(error)),
        Err(_) => {
            *write_failed_at = Some(Instant::now());
            Ok(())
        }
    }
}

fn finish_detached_reset(
    connection: &HttpConnection<'_>,
    engine: &CoreHandle,
    pending: Option<PendingReset>,
) {
    let Some(pending) = pending else {
        return;
    };
    while !connection.is_stopping() {
        let remaining = pending.due_at().saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            pending.execute(engine);
            return;
        }
        std::thread::sleep(remaining.min(Duration::from_millis(20)));
    }
}

fn exchange(
    connection: &mut HttpConnection<'_>,
    engine: &CoreHandle,
    driver_ingress: IngressPort,
    driver_registry: Arc<DriverRegistry>,
) -> Result<(), FrameError> {
    let mut session = Session::default();
    let mut driver = DriverPeer::with_registry(driver_ingress, driver_registry);
    let mut binary = Vec::new();
    let mut filled = 0;
    let mut control = [0; 125];
    let mut fragmented = false;
    let mut write_failed_at: Option<Instant> = None;
    let outcome = loop {
        let now = Instant::now();
        if let Some(failed_at) = write_failed_at {
            let remaining =
                WRITE_FAILED_DRAIN_TIMEOUT.saturating_sub(now.saturating_duration_since(failed_at));
            if remaining.is_zero() {
                break Ok(());
            }
            match connection.has_incoming(remaining) {
                Ok(true) => {}
                Ok(false) => break Ok(()),
                Err(error) if is_peer_close(connection, &error) => break Ok(()),
                Err(error) => break Err(FrameError::Io(error)),
            }
        } else {
            let driver_active = driver.driver_name().is_some();
            let poll_timeout = if driver_active {
                Some(Duration::from_millis(4))
            } else if let Some(wait) = session.next_feed_wait(now) {
                Some(
                    wait.min(Duration::from_millis(20))
                        .max(Duration::from_millis(1)),
                )
            } else if session.has_routing_subscription() {
                Some(Duration::from_millis(25))
            } else {
                None
            };
            if let Some(poll_timeout) = poll_timeout {
                let has_incoming = match connection.has_incoming(poll_timeout) {
                    Ok(ready) => ready,
                    Err(error) => break Err(FrameError::Io(error)),
                };
                if !has_incoming {
                    if driver_active {
                        let outgoing = driver.poll_outgoing(engine);
                        if outgoing.len() > MAX_PAYLOAD {
                            break Err(FrameError::Close(TOO_LARGE));
                        }
                        if !outgoing.is_empty()
                            && let Err(error) =
                                try_write_frame(connection, BINARY, &outgoing, &mut write_failed_at)
                        {
                            break Err(error);
                        }
                    }
                    if write_failed_at.is_none() {
                        let driver_connected = driver.driver_name().is_some()
                            || engine.calibration_status().driver_connected;
                        let update =
                            session.poll_due_with_driver(engine, driver_connected, Instant::now());
                        if update.len() > MAX_PAYLOAD {
                            break Err(FrameError::Close(TOO_LARGE));
                        }
                        if !update.is_empty()
                            && let Err(error) =
                                try_write_frame(connection, BINARY, &update, &mut write_failed_at)
                        {
                            break Err(error);
                        }
                    }
                    continue;
                }
            }
        }
        let Header { fin, opcode, len } = match read_header(connection) {
            Ok(header) => header,
            Err(FrameError::Io(error))
                if write_failed_at.is_some() && is_peer_close(connection, &error) =>
            {
                break Ok(());
            }
            Err(error) => break Err(error),
        };
        match opcode {
            BINARY if !fragmented => {}
            CONTINUATION if fragmented => {}
            0x1 if !fragmented => break Err(FrameError::Close(UNSUPPORTED_DATA)),
            CLOSE | PING | PONG => {
                let payload = &mut control[..len];
                if let Err(error) = read_payload(connection, payload) {
                    break Err(FrameError::Io(error));
                }
                match opcode {
                    CLOSE => {
                        if let Err(error) = validate_close(payload) {
                            break Err(error);
                        }
                        let _ = try_write_frame(connection, CLOSE, payload, &mut write_failed_at);
                        break Ok(());
                    }
                    PING => {
                        if let Err(error) =
                            try_write_frame(connection, PONG, payload, &mut write_failed_at)
                        {
                            break Err(error);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            _ => break Err(FrameError::Close(PROTOCOL_ERROR)),
        }
        let end = filled + len;
        if end > MAX_PAYLOAD {
            break Err(FrameError::Close(TOO_LARGE));
        }
        if binary.len() < end {
            binary.resize(end, 0);
        }
        if let Err(error) = read_payload(connection, &mut binary[filled..end]) {
            break Err(FrameError::Io(error));
        }
        fragmented = !fin;
        if fin {
            let driver_reply = driver.handle_incoming(&binary[..end], engine, |_| false);
            if write_failed_at.is_none() {
                if driver_reply.len() > MAX_PAYLOAD {
                    break Err(FrameError::Close(TOO_LARGE));
                }
                if !driver_reply.is_empty()
                    && let Err(error) =
                        try_write_frame(connection, BINARY, &driver_reply, &mut write_failed_at)
                {
                    break Err(error);
                }
            }
            let driver_connected =
                driver.driver_name().is_some() || engine.calibration_status().driver_connected;
            let response =
                session.handle_bundle_with_driver(&binary[..end], engine, driver_connected);
            if write_failed_at.is_none() {
                if response.len() > MAX_PAYLOAD {
                    break Err(FrameError::Close(TOO_LARGE));
                }
                if !response.is_empty()
                    && let Err(error) =
                        try_write_frame(connection, BINARY, &response, &mut write_failed_at)
                {
                    break Err(error);
                }
            }
            filled = 0;
        } else {
            filled = end;
        }
    };
    let should_finish_reset = matches!(&outcome, Ok(()))
        || matches!(
            &outcome,
            Err(FrameError::Io(error)) if is_peer_close(connection, error)
        );
    if should_finish_reset {
        finish_detached_reset(connection, engine, session.take_pending_reset());
    }
    outcome
}

fn read_payload(connection: &mut HttpConnection<'_>, bytes: &mut [u8]) -> io::Result<()> {
    let mut mask = [0; 4];
    connection.read_exact(&mut mask)?;
    connection.read_exact(bytes)?;
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte ^= mask[i % 4];
    }
    Ok(())
}

fn validate_close(payload: &[u8]) -> Result<(), FrameError> {
    match payload {
        [] => Ok(()),
        [a, b, reason @ ..] => {
            let status = u16::from_be_bytes([*a, *b]);
            if !matches!(status, 1000..=1003 | 1007..=1014 | 3000..=4999) {
                return Err(FrameError::Close(PROTOCOL_ERROR));
            }
            str::from_utf8(reason)
                .map(|_| ())
                .map_err(|_| FrameError::Close(INVALID_PAYLOAD))
        }
        _ => Err(FrameError::Close(PROTOCOL_ERROR)),
    }
}

fn write_frame(connection: &mut HttpConnection<'_>, opcode: u8, payload: &[u8]) -> io::Result<()> {
    let mut header = [0; 10];
    header[0] = 0x80 | opcode;
    let len = payload.len();
    let header_len = if len <= 125 {
        header[1] = len as u8;
        2
    } else if let Ok(len) = u16::try_from(len) {
        header[1] = 126;
        header[2..4].copy_from_slice(&len.to_be_bytes());
        4
    } else {
        header[1] = 127;
        header[2..].copy_from_slice(&(len as u64).to_be_bytes());
        10
    };
    connection.write_all(&header[..header_len])?;
    connection.write_all(payload)
}
