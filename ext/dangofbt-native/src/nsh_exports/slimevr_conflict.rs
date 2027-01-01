use std::net::SocketAddrV4;

use dangofbt_host::StartupStage;
use nsh_core::element::{Instance, blocking};

use super::{DangoFbtEngineSession, StartupFailure};

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use self::unix as platform;
#[cfg(windows)]
use self::windows as platform;

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod platform {
    use super::SocketAddrV4;

    pub(super) fn find_owner(_: SocketAddrV4) -> Option<u32> {
        None
    }

    pub(super) fn close_owner(_: SocketAddrV4, _: u32) -> Result<(), String> {
        Err("Closing SlimeVR Server requires a desktop platform".into())
    }
}

fn failed_endpoint(failure: &StartupFailure) -> Option<SocketAddrV4> {
    // Windows can report WSAEACCES when the first socket uses SO_EXCLUSIVEADDRUSE.
    if failure.stage != StartupStage::UdpTrackerBind.as_str()
        || !(failure.addr_in_use || cfg!(windows))
    {
        return None;
    }
    failure
        .endpoint
        .parse::<SocketAddrV4>()
        .ok()
        .filter(|addr| addr.port() != 0)
}

fn endpoint(this: &Instance<DangoFbtEngineSession>) -> Option<SocketAddrV4> {
    this.with(|session| session.startup_error.as_ref().and_then(failed_endpoint))
}

pub(super) async fn find(this: Instance<DangoFbtEngineSession>) -> Result<Option<u32>, String> {
    let Some(endpoint) = endpoint(&this) else {
        return Ok(None);
    };
    blocking(move || platform::find_owner(endpoint))
        .await
        .map_err(|err| err.to_string())
}

pub(super) async fn close(this: Instance<DangoFbtEngineSession>, pid: u32) -> Result<(), String> {
    let endpoint = endpoint(&this).ok_or("No tracker port conflict")?;
    blocking(move || platform::close_owner(endpoint, pid))
        .await
        .map_err(|err| err.to_string())?
}

#[cfg(any(windows, target_os = "linux", target_os = "macos", test))]
fn is_server_command(image: &str, mut args: impl Iterator<Item = impl AsRef<str>>) -> bool {
    fn basename(path: &str) -> &str {
        path.rsplit(['/', '\\']).next().unwrap_or_default()
    }
    let image = basename(image);
    let image = match image.rsplit_once('.') {
        Some((name, ext)) if ext.eq_ignore_ascii_case("exe") => name,
        _ => image,
    };
    if ["slimevr", "slimevr-server", "SlimeVR Server"]
        .iter()
        .any(|name| image.eq_ignore_ascii_case(name))
    {
        return true;
    }
    if !image.eq_ignore_ascii_case("java") && !image.eq_ignore_ascii_case("javaw") {
        return false;
    }
    // Only inspect the Java entry point, never arguments passed to another application.
    while let Some(arg) = args.next() {
        match arg.as_ref() {
            "-jar" => {
                return args
                    .next()
                    .is_some_and(|jar| basename(jar.as_ref()).eq_ignore_ascii_case("slimevr.jar"));
            }
            "-cp" | "-classpath" | "--class-path" => {
                let _ = args.next();
            }
            "dev.slimevr.desktop.Main" | "dev.slimevr.Main" => return true,
            option if option.starts_with('-') => continue,
            _ => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_failed_tracker_endpoint_can_be_recovered() {
        let mut failure = StartupFailure {
            stage: StartupStage::UdpTrackerBind.as_str().into(),
            endpoint: "127.0.0.1:16969".into(),
            addr_in_use: true,
            message: String::new(),
        };
        assert_eq!(
            failed_endpoint(&failure),
            Some("127.0.0.1:16969".parse().unwrap())
        );
        failure.stage = StartupStage::SolarXrWsBind.as_str().into();
        assert_eq!(failed_endpoint(&failure), None);
    }

    #[test]
    fn recognizes_the_server_not_an_unrelated_java_program() {
        let matches = |image: &str, args: &[&str]| is_server_command(image, args.iter());
        assert!(matches(
            r"C:\Program Files\SlimeVR\jre\bin\java.exe",
            &[
                "-Xmx128M",
                "-jar",
                r"C:\Program Files\SlimeVR\slimevr.jar",
                "--steam",
                "run"
            ]
        ));
        assert!(matches("javaw.exe", &["-jar", "slimevr.jar"]));
        assert!(matches(
            "/usr/bin/java",
            &["-cp", "classes", "dev.slimevr.desktop.Main"]
        ));
        assert!(!matches(
            "java",
            &["-jar", "/opt/slimevr/tools.jar", "-jar", "slimevr.jar"]
        ));
        assert!(!matches("java", &["some.Main", "dev.slimevr.Main"]));
        assert!(!matches("java", &["-jar", "not-slimevr.jar"]));
        assert!(!matches("java", &["-jar"]));
        assert!(!matches("vrserver.exe", &["-jar", "slimevr.jar"]));
        assert!(!matches("DangoFBT.exe", &[]));
    }
}
