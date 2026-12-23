//! Pure-std Discord Rich Presence local IPC client (`discord-ipc-0..9`).
//!
//! Zero background threads or open pipes when disabled (`discordPresence == false`).

use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(test)]
use dangofbt_host_core::brand;
use dangofbt_host_core::{LogLevel, ServerLogBuffer, json_escape};

/// Environment variable supplying the Discord Application Client ID for Rich Presence.
pub const DANGOFBT_DISCORD_CLIENT_ID_ENV: &str = "DANGOFBT_DISCORD_CLIENT_ID";

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;
const MAX_IPC_FRAME_BYTES: usize = 64 * 1024;
const RECONNECT_BACKOFF: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscordActivity {
    pub state_text: String,
    pub large_image_text: String,
}

#[derive(Default)]
struct SharedState {
    desired: Option<DiscordActivity>,
    stopping: bool,
    logs: Option<Arc<ServerLogBuffer>>,
}

type WorkerSlot = Option<Arc<(Mutex<SharedState>, Condvar)>>;

/// Manages a lazy Discord Rich Presence worker that exits without blocking the caller thread.
pub struct DiscordPresenceClient {
    active: Mutex<WorkerSlot>,
    logs: Mutex<Option<Arc<ServerLogBuffer>>>,
    missing_client_id_logged: AtomicBool,
}

impl std::fmt::Debug for DiscordPresenceClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiscordPresenceClient")
            .finish_non_exhaustive()
    }
}

impl Default for DiscordPresenceClient {
    fn default() -> Self {
        Self::new()
    }
}

fn configured_discord_client_id() -> Option<String> {
    std::env::var(DANGOFBT_DISCORD_CLIENT_ID_ENV)
        .ok()
        .map(|val| val.trim().to_owned())
        .filter(|val| !val.is_empty())
}

impl DiscordPresenceClient {
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: Mutex::new(None),
            logs: Mutex::new(None),
            missing_client_id_logged: AtomicBool::new(false),
        }
    }

    /// Attaches a server log buffer for reporting connection and activity errors.
    pub fn set_log_buffer(&self, logs: Option<Arc<ServerLogBuffer>>) {
        *self.logs.lock().expect("discord logs lock poisoned") = logs.clone();
        if let Some(shared) = self
            .active
            .lock()
            .expect("discord worker lock poisoned")
            .as_ref()
        {
            shared
                .0
                .lock()
                .expect("discord presence state poisoned")
                .logs = logs;
        }
    }

    /// Updates or disables Discord Rich Presence without blocking on IPC pipe I/O.
    pub fn set_activity(&self, activity: Option<DiscordActivity>) {
        let logs = self
            .logs
            .lock()
            .expect("discord logs lock poisoned")
            .clone();
        let mut active = self.active.lock().expect("discord worker lock poisoned");
        let Some(activity) = activity else {
            if let Some(shared) = active.take() {
                let (lock, cvar) = &*shared;
                let mut state = lock.lock().expect("discord presence state poisoned");
                state.desired = None;
                state.stopping = true;
                cvar.notify_all();
            }
            return;
        };

        let Some(client_id) = configured_discord_client_id() else {
            if let Some(shared) = active.take() {
                let (lock, cvar) = &*shared;
                let mut state = lock.lock().expect("discord presence state poisoned");
                state.desired = None;
                state.stopping = true;
                cvar.notify_all();
            }
            if !self.missing_client_id_logged.swap(true, Ordering::AcqRel)
                && let Some(logs) = logs
            {
                logs.info(
                    "discord",
                    format!(
                        "Discord Rich Presence inactive: set {DANGOFBT_DISCORD_CLIENT_ID_ENV} to enable"
                    ),
                );
            }
            return;
        };
        self.missing_client_id_logged
            .store(false, Ordering::Release);

        if let Some(shared) = active.as_ref() {
            let (lock, cvar) = &**shared;
            let mut state = lock.lock().expect("discord presence state poisoned");
            if !state.stopping {
                state.logs = logs;
                if state.desired.as_ref() != Some(&activity) {
                    state.desired = Some(activity);
                    cvar.notify_all();
                }
                return;
            }
        }

        let shared = Arc::new((
            Mutex::new(SharedState {
                desired: Some(activity),
                stopping: false,
                logs,
            }),
            Condvar::new(),
        ));
        let worker_shared = Arc::clone(&shared);
        if thread::Builder::new()
            .name("dangofbt-discord-rpc".into())
            .spawn(move || run_worker(worker_shared, client_id))
            .is_ok()
        {
            *active = Some(shared);
        }
    }
}

impl Drop for DiscordPresenceClient {
    fn drop(&mut self) {
        self.set_activity(None);
    }
}

fn log_shared(shared: &Mutex<SharedState>, level: LogLevel, message: String) {
    let logs = shared
        .lock()
        .expect("discord presence state poisoned")
        .logs
        .clone();
    if let Some(logs) = logs {
        logs.push(level, "discord", message);
    }
}

fn log_warn_once(shared: &Mutex<SharedState>, last_error: &mut Option<String>, message: String) {
    if last_error.as_deref() == Some(message.as_str()) {
        return;
    }
    *last_error = Some(message.clone());
    log_shared(shared, LogLevel::Warn, message);
}

fn wait_backoff(shared: &(Mutex<SharedState>, Condvar), duration: Duration) {
    let deadline = Instant::now() + duration;
    let (lock, cvar) = shared;
    let mut state = lock.lock().expect("discord presence state poisoned");
    while !state.stopping && state.desired.is_some() {
        let Some(remaining) = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
        else {
            break;
        };
        (state, _) = cvar
            .wait_timeout(state, remaining)
            .expect("discord presence state poisoned");
    }
}

fn run_worker(shared: Arc<(Mutex<SharedState>, Condvar)>, client_id: String) {
    let start_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let pid = std::process::id();
    let mut conn: Option<Box<dyn ReadWriteSend>> = None;
    let mut last_sent: Option<DiscordActivity> = None;
    let mut last_error: Option<String> = None;
    let mut nonce_seq = 1u64;

    loop {
        let desired = {
            let (lock, cvar) = &*shared;
            let mut state = lock.lock().expect("discord presence state poisoned");
            while !state.stopping
                && state.desired.is_some()
                && state.desired == last_sent
                && conn.is_some()
            {
                state = cvar.wait(state).expect("discord presence state poisoned");
            }
            if state.stopping || state.desired.is_none() {
                break;
            }
            state.desired.clone()
        };
        let Some(activity) = desired else {
            break;
        };

        if conn.is_none() {
            match connect_and_handshake(&client_id) {
                Ok((stream, endpoint)) => {
                    conn = Some(stream);
                    last_sent = None;
                    last_error = None;
                    log_shared(
                        &shared.0,
                        LogLevel::Info,
                        format!("Connected Discord Rich Presence ({endpoint})"),
                    );
                }
                Err(err) => {
                    log_warn_once(
                        &shared.0,
                        &mut last_error,
                        format!("Discord Rich Presence unavailable: {err}"),
                    );
                    wait_backoff(&shared, RECONNECT_BACKOFF);
                    continue;
                }
            }
        }

        if let Some(stream) = conn.as_mut() {
            let nonce = format!("dangofbt-{nonce_seq}");
            nonce_seq = nonce_seq.wrapping_add(1);
            match send_activity(stream, pid, start_unix, &activity, &nonce) {
                Ok(()) => {
                    last_sent = Some(activity);
                    last_error = None;
                }
                Err(err) => {
                    log_warn_once(
                        &shared.0,
                        &mut last_error,
                        format!("Discord Rich Presence update failed: {err}"),
                    );
                    conn = None;
                    last_sent = None;
                    wait_backoff(&shared, RECONNECT_BACKOFF);
                }
            }
        }
    }

    if let Some(mut stream) = conn {
        let _ = write_ipc_frame(&mut stream, OP_CLOSE, "{}");
        log_shared(
            &shared.0,
            LogLevel::Info,
            "Disconnected Discord Rich Presence".to_owned(),
        );
    }
}

trait ReadWriteSend: Read + Write + Send {}
impl<T: Read + Write + Send> ReadWriteSend for T {}

fn connect_and_handshake(client_id: &str) -> io::Result<(Box<dyn ReadWriteSend>, String)> {
    #[cfg(windows)]
    {
        let mut last_err: Option<io::Error> = None;
        for idx in 0..10 {
            let path = format!(r"\\.\pipe\discord-ipc-{idx}");
            match std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
            {
                Ok(file) => {
                    let mut stream: Box<dyn ReadWriteSend> = Box::new(file);
                    match handshake(&mut *stream, client_id) {
                        Ok(()) => return Ok((stream, path)),
                        Err(err) => last_err = Some(err),
                    }
                }
                Err(err) if last_err.is_none() => last_err = Some(err),
                Err(_) => {}
            }
        }
        Err(last_err.unwrap_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "Discord IPC pipe not found")
        }))
    }
    #[cfg(unix)]
    {
        use std::os::unix::net::UnixStream;
        use std::path::PathBuf;

        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Some(xdg) = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
            let base = PathBuf::from(xdg);
            dirs.push(base.clone());
            dirs.push(base.join("app/com.discordapp.Discord"));
            dirs.push(base.join("snap.discord"));
        }
        dirs.push(std::env::temp_dir());

        let mut last_err: Option<io::Error> = None;
        for dir in dirs {
            for idx in 0..10 {
                let candidate = dir.join(format!("discord-ipc-{idx}"));
                match UnixStream::connect(&candidate) {
                    Ok(stream) => {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
                        let mut stream: Box<dyn ReadWriteSend> = Box::new(stream);
                        match handshake(&mut *stream, client_id) {
                            Ok(()) => return Ok((stream, candidate.display().to_string())),
                            Err(err) => last_err = Some(err),
                        }
                    }
                    Err(err) if last_err.is_none() => last_err = Some(err),
                    Err(_) => {}
                }
            }
        }
        Err(last_err.unwrap_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "Discord IPC socket not found")
        }))
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = client_id;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Discord IPC unsupported on this platform",
        ))
    }
}

pub(crate) fn write_ipc_frame(
    writer: &mut dyn Write,
    opcode: u32,
    json_payload: &str,
) -> io::Result<()> {
    let bytes = json_payload.as_bytes();
    let len = u32::try_from(bytes.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "IPC payload too large"))?;
    let mut frame = Vec::with_capacity(8 + bytes.len());
    frame.extend_from_slice(&opcode.to_le_bytes());
    frame.extend_from_slice(&len.to_le_bytes());
    frame.extend_from_slice(bytes);
    writer.write_all(&frame)?;
    writer.flush()
}

pub(crate) fn read_ipc_frame(reader: &mut dyn Read) -> io::Result<(u32, String)> {
    let mut header = [0u8; 8];
    reader.read_exact(&mut header)?;
    let opcode = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
    if len > MAX_IPC_FRAME_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Discord IPC frame exceeded limit",
        ));
    }
    let mut payload = vec![0u8; len];
    reader.read_exact(&mut payload)?;
    let text = String::from_utf8(payload)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    Ok((opcode, text))
}

fn read_non_ping_frame(stream: &mut dyn ReadWriteSend) -> io::Result<(u32, String)> {
    for _ in 0..8 {
        let (opcode, payload) = read_ipc_frame(stream)?;
        if opcode == OP_PING {
            write_ipc_frame(stream, OP_PONG, &payload)?;
            continue;
        }
        return Ok((opcode, payload));
    }
    Err(io::Error::other("excessive Discord IPC ping frames"))
}

fn is_ipc_error(reply: &str) -> bool {
    reply.contains(r#""evt":"ERROR""#) || reply.contains(r#""evt": "ERROR""#)
}

fn handshake(stream: &mut dyn ReadWriteSend, client_id: &str) -> io::Result<()> {
    let payload = format!(r#"{{"v":1,"client_id":"{}"}}"#, json_escape(client_id));
    write_ipc_frame(stream, OP_HANDSHAKE, &payload)?;
    let (opcode, reply) = read_non_ping_frame(stream)?;
    if opcode != OP_FRAME {
        return Err(io::Error::other("Discord IPC handshake rejected"));
    }
    if is_ipc_error(&reply) {
        return Err(io::Error::other(format!(
            "Discord IPC handshake error: {reply}"
        )));
    }
    Ok(())
}

fn build_set_activity_payload(
    pid: u32,
    start_unix: u64,
    activity: &DiscordActivity,
    nonce: &str,
) -> String {
    let state_trimmed = activity.state_text.trim();
    let state_field = if state_trimmed.chars().count() >= 2 {
        format!(r#""state":"{}","#, json_escape(state_trimmed))
    } else {
        String::new()
    };
    let large_text_trimmed = activity.large_image_text.trim();
    let large_text_field = if large_text_trimmed.is_empty() {
        String::new()
    } else {
        format!(r#","large_text":"{}""#, json_escape(large_text_trimmed))
    };
    let nonce_esc = json_escape(nonce);
    format!(
        r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{pid},"activity":{{{state_field}"timestamps":{{"start":{start_unix}}},"assets":{{"large_image":"icon"{large_text_field}}}}}}},"nonce":"{nonce_esc}"}}"#
    )
}

fn send_activity(
    stream: &mut dyn ReadWriteSend,
    pid: u32,
    start_unix: u64,
    activity: &DiscordActivity,
    nonce: &str,
) -> io::Result<()> {
    let payload = build_set_activity_payload(pid, start_unix, activity, nonce);
    write_ipc_frame(stream, OP_FRAME, &payload)?;
    let (opcode, reply) = read_non_ping_frame(stream)?;
    if opcode == OP_CLOSE {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "Discord IPC closed",
        ));
    }
    if is_ipc_error(&reply) {
        return Err(io::Error::other(format!(
            "Discord IPC SET_ACTIVITY error: {reply}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn discord_ipc_frame_round_trips_handshake_ping_pong_and_set_activity() {
        const TEST_CLIENT_ID: &str = "1000000000000000000";
        let mut wire = Vec::new();
        let hs = format!(r#"{{"v":1,"client_id":"{TEST_CLIENT_ID}"}}"#);
        write_ipc_frame(&mut wire, OP_HANDSHAKE, &hs).unwrap();
        let mut reader = Cursor::new(wire);
        let (op, val) = read_ipc_frame(&mut reader).unwrap();
        assert_eq!(op, OP_HANDSHAKE);
        assert!(val.contains(TEST_CLIENT_ID));
        assert!(val.contains(r#""v":1"#));

        struct MockPipe {
            rx: Cursor<Vec<u8>>,
            tx: Vec<u8>,
        }
        impl Read for MockPipe {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.rx.read(buf)
            }
        }
        impl Write for MockPipe {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.tx.extend_from_slice(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut incoming = Vec::new();
        write_ipc_frame(&mut incoming, OP_PING, r#"{"ping":1}"#).unwrap();
        write_ipc_frame(&mut incoming, OP_FRAME, r#"{"evt":"READY"}"#).unwrap();
        let mut pipe = MockPipe {
            rx: Cursor::new(incoming),
            tx: Vec::new(),
        };
        let (frame_op, frame_body) = read_non_ping_frame(&mut pipe).unwrap();
        assert_eq!(frame_op, OP_FRAME);
        assert!(frame_body.contains("READY"));
        let mut sent = Cursor::new(pipe.tx);
        let (pong_op, pong_body) = read_ipc_frame(&mut sent).unwrap();
        assert_eq!(pong_op, OP_PONG);
        assert_eq!(pong_body, r#"{"ping":1}"#);
    }

    #[test]
    fn write_ipc_frame_writes_in_single_call_and_send_activity_validates_state_and_errors() {
        struct CountingPipe {
            rx: Cursor<Vec<u8>>,
            writes: Vec<Vec<u8>>,
        }
        impl Read for CountingPipe {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.rx.read(buf)
            }
        }
        impl Write for CountingPipe {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.writes.push(buf.to_vec());
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut ok_reply = Vec::new();
        write_ipc_frame(
            &mut ok_reply,
            OP_FRAME,
            r#"{"cmd":"SET_ACTIVITY","evt":null}"#,
        )
        .unwrap();
        let mut pipe = CountingPipe {
            rx: Cursor::new(ok_reply),
            writes: Vec::new(),
        };
        let brand_label = format!("{} {}", brand::APP_NAME, brand::APP_VERSION);
        send_activity(
            &mut pipe,
            42,
            1_700_000_000,
            &DiscordActivity {
                state_text: String::new(),
                large_image_text: brand_label.clone(),
            },
            "n1",
        )
        .unwrap();
        assert_eq!(pipe.writes.len(), 1);
        let payload = std::str::from_utf8(&pipe.writes[0][8..]).unwrap();
        assert!(!payload.contains(r#""state":"#));

        let mut err_reply = Vec::new();
        write_ipc_frame(
            &mut err_reply,
            OP_FRAME,
            r#"{"cmd":"SET_ACTIVITY","evt":"ERROR","data":{"code":4000,"message":"bad"}}"#,
        )
        .unwrap();
        let mut err_pipe = CountingPipe {
            rx: Cursor::new(err_reply),
            writes: Vec::new(),
        };
        let err = send_activity(
            &mut err_pipe,
            42,
            1_700_000_000,
            &DiscordActivity {
                state_text: "Using 3 trackers".into(),
                large_image_text: brand_label,
            },
            "n2",
        )
        .unwrap_err();
        assert!(err.to_string().contains("ERROR"));
        let payload2 = std::str::from_utf8(&err_pipe.writes[0][8..]).unwrap();
        assert!(payload2.contains(r#""state":"Using 3 trackers""#));
    }

    #[test]
    fn unset_client_id_logs_once_and_does_not_spawn_worker() {
        if configured_discord_client_id().is_some() {
            return;
        }
        let logs = Arc::new(ServerLogBuffer::with_capacity(16));
        let client = DiscordPresenceClient::new();
        client.set_log_buffer(Some(Arc::clone(&logs)));
        let activity = DiscordActivity {
            state_text: "Using 5 trackers".into(),
            large_image_text: "DangoFBT".into(),
        };
        client.set_activity(Some(activity.clone()));
        client.set_activity(Some(activity));

        assert!(client.active.lock().unwrap().is_none());
        let entries = logs.snapshot();
        let notices: Vec<_> = entries
            .iter()
            .filter(|e| e.source.as_ref() == "discord" && e.level == LogLevel::Info)
            .collect();
        assert_eq!(notices.len(), 1);
        assert!(notices[0].message.contains(DANGOFBT_DISCORD_CLIENT_ID_ENV));
    }
}
