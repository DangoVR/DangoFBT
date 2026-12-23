//! Enforces single-instance startup ownership on Linux before `nsh-linux-app`
//! runs `nsh_engine::updates::launch()`.
//!
//! In NSH 0.10.1, `nsh-linux-app::main()` executes `updates::launch()` (which
//! promotes `next.nshpkg` -> `trying.nshpkg` and discards abandoned trials)
//! before GTK's `GApplication` single-instance coordination runs. The generated
//! runner registers native modules (`__nsh_native_module()`) before calling
//! `nsh_linux_app::main()`, so acquiring a kernel `flock` lock here serializes
//! cold starts and prevents secondary launches from touching `updates/extensions/`.

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use gtk4::gio::prelude::ToVariant;
use rustix::fs::{FlockOperation, flock};

const WAIT_STEPS: u32 = 50;
const WAIT_STEP: Duration = Duration::from_millis(100);
const RESTART_POLL: Duration = Duration::from_millis(50);

/// Held for the lifetime of the primary packaged process so the kernel releases
/// the exclusive `flock` automatically if the process exits or crashes.
static INSTANCE_LOCK: OnceLock<File> = OnceLock::new();

fn sanitize_id(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn dbus_object_path(app_id: &str) -> String {
    let mut path = String::with_capacity(app_id.len() + 1);
    path.push('/');
    for ch in app_id.chars() {
        if ch == '.' {
            path.push('/');
        } else if ch.is_ascii_alphanumeric() || ch == '_' {
            path.push(ch);
        } else {
            path.push('_');
        }
    }
    path
}

fn packaged_single_instance_id_in(app_dir: &Path, fallback_app_id: &str) -> Option<String> {
    let text = fs::read_to_string(app_dir.join("app.json")).ok()?;
    let json = serde_json::from_str::<serde_json::Value>(&text).ok()?;
    if !json
        .get("singleInstance")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
    {
        return None;
    }
    let id = json
        .get("id")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or(fallback_app_id);
    Some(id.to_owned())
}

fn configured_packaged_single_instance_id(fallback_app_id: &str) -> Option<String> {
    // Development and test runs set `NSH_APP_DIR` and do not run `nsh-linux-app`.
    if std::env::var_os("NSH_APP_DIR").is_some() {
        return None;
    }
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let app_dir = exe.parent()?.join("nsh");
    packaged_single_instance_id_in(&app_dir, fallback_app_id)
}

fn lock_file_path(app_id: &str) -> Option<PathBuf> {
    let file_name = format!("dangofbt-instance-{}.lock", sanitize_id(app_id));
    if let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
        let dir = PathBuf::from(runtime_dir);
        if dir.is_dir() {
            return Some(dir.join(file_name));
        }
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|home| PathBuf::from(home).join(".local/share"))
        })?;
    let dir = base.join(sanitize_id(app_id));
    let _ = fs::create_dir_all(&dir);
    Some(dir.join(file_name))
}

fn try_acquire_lock(path: &Path) -> Result<Option<File>, std::io::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    match flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(Some(file)),
        Err(rustix::io::Errno::WOULDBLOCK) => Ok(None),
        Err(err) => Err(std::io::Error::from_raw_os_error(err.raw_os_error())),
    }
}

fn pid_is_alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

fn wait_for_restarted_predecessor() {
    let Some(pid) = nsh_core::restart::wait_for_pid() else {
        return;
    };
    let deadline = Instant::now() + nsh_core::restart::WAIT_LIMIT;
    while pid_is_alive(pid) && Instant::now() < deadline {
        thread::sleep(RESTART_POLL);
    }
}

fn activate_args() -> gtk4::glib::Variant {
    let platform_data = gtk4::glib::VariantDict::new(None).end();
    gtk4::glib::Variant::tuple_from_iter([platform_data])
}

/// Checks whether `app_id` currently owns its session D-Bus name without
/// starting or claiming the name, and invokes `org.freedesktop.Application.Activate`.
fn try_activate_running_gtk_instance(app_id: &str) -> bool {
    let Ok(bus) =
        gtk4::gio::bus_get_sync(gtk4::gio::BusType::Session, gtk4::gio::Cancellable::NONE)
    else {
        return false;
    };
    let owned = bus
        .call_sync(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "NameHasOwner",
            Some(&(app_id,).to_variant()),
            Some(gtk4::glib::VariantTy::new("(b)").expect("valid D-Bus signature")),
            gtk4::gio::DBusCallFlags::NONE,
            1_000,
            gtk4::gio::Cancellable::NONE,
        )
        .ok()
        .and_then(|reply| reply.get::<(bool,)>())
        .is_some_and(|(owned,)| owned);
    if !owned {
        return false;
    }

    let object_path = dbus_object_path(app_id);
    bus.call_sync(
        Some(app_id),
        &object_path,
        "org.freedesktop.Application",
        "Activate",
        Some(&activate_args()),
        None,
        gtk4::gio::DBusCallFlags::NONE,
        5_000,
        gtk4::gio::Cancellable::NONE,
    )
    .is_ok()
}

/// Acquires single-instance startup ownership for packaged Linux launches before
/// `nsh_linux_app::main()` executes `updates::launch()`.
///
/// If another instance already owns the lock, forwards activation over D-Bus
/// and exits cleanly (`0`) without touching `updates/extensions/`. Fails closed
/// (`exit(1)`) if exclusive startup ownership cannot be established.
pub(crate) fn enforce_before_launch(fallback_app_id: &str) {
    if std::env::args_os().any(|arg| arg == "--overlay") {
        return;
    }
    if INSTANCE_LOCK.get().is_some() {
        return;
    }
    let Some(effective_id) = configured_packaged_single_instance_id(fallback_app_id) else {
        return;
    };
    if nsh_core::restart::wait_for_pid().is_some() {
        wait_for_restarted_predecessor();
    }
    let Some(lock_path) = lock_file_path(&effective_id) else {
        eprintln!(
            "dangofbt: cannot determine linux single-instance lock path for {effective_id}; aborting startup"
        );
        std::process::exit(1);
    };

    match try_acquire_lock(&lock_path) {
        Ok(Some(file)) => {
            let _ = INSTANCE_LOCK.set(file);
            return;
        }
        Ok(None) => {}
        Err(err) => {
            eprintln!(
                "dangofbt: linux single-instance lock failed at {}: {err}; aborting startup",
                lock_path.display()
            );
            std::process::exit(1);
        }
    }

    // Another primary instance holds the exclusive lock. Wait for its D-Bus name
    // to appear so we can raise its window; if the primary exits while starting,
    // re-acquire the lock and become primary.
    for step in 0..WAIT_STEPS {
        if try_activate_running_gtk_instance(&effective_id) {
            std::process::exit(0);
        }
        if let Ok(Some(file)) = try_acquire_lock(&lock_path) {
            let _ = INSTANCE_LOCK.set(file);
            return;
        }
        if step + 1 < WAIT_STEPS {
            thread::sleep(WAIT_STEP);
        }
    }

    // Primary still holds the lock after waiting: exit cleanly without entering
    // `updates::launch()` and corrupting pending extension trials.
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_path(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "dangofbt-linux-si-{}-{label}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn flock_serializes_primary_and_allows_takeover_after_release() {
        let dir = temp_path("flock");
        let lock_path = dir.join("instance.lock");

        let first = try_acquire_lock(&lock_path)
            .unwrap()
            .expect("first holder acquires exclusive lock");
        assert!(
            try_acquire_lock(&lock_path).unwrap().is_none(),
            "second caller must see lock held"
        );

        drop(first);
        let second = try_acquire_lock(&lock_path)
            .unwrap()
            .expect("next caller acquires lock once released");
        drop(second);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_packaged_app_json_single_instance_and_dbus_path() {
        let dir = temp_path("app-json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("app.json"),
            r#"{"id":"dev.dangovr.dangofbt","singleInstance":true}"#,
        )
        .unwrap();
        assert_eq!(
            packaged_single_instance_id_in(&dir, "fallback"),
            Some("dev.dangovr.dangofbt".to_owned())
        );

        fs::write(
            dir.join("app.json"),
            r#"{"id":"dev.dangovr.dangofbt","singleInstance":false}"#,
        )
        .unwrap();
        assert_eq!(packaged_single_instance_id_in(&dir, "fallback"), None);

        assert_eq!(
            dbus_object_path("dev.dangovr.dangofbt"),
            "/dev/dangovr/dangofbt"
        );
        assert_eq!(activate_args().type_().as_str(), "(a{sv})");
        assert_eq!(sanitize_id("com/example:app"), "com_example_app");
        let _ = fs::remove_dir_all(&dir);
    }
}
