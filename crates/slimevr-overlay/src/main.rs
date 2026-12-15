//! Windowless SteamVR overlay. The desktop owns calibration and closes stdin to dismiss it.

#[cfg(any(windows, test))]
mod feed;
#[cfg(windows)]
mod openvr;
#[cfg(windows)]
mod render;

#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
fn run() -> Result<(), String> {
    use std::io::{self, BufReader, IsTerminal};

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let example = |title: &std::ffi::OsStr, detail: &std::ffi::OsStr| slimevr_overlay::Prompt {
        title: title.to_string_lossy().into_owned(),
        detail: detail.to_string_lossy().into_owned(),
    };
    let feed = match args.as_slice() {
        [mode, path, title, detail] if mode == "--preview" => {
            let renderer = render::Renderer::new(0)?;
            let image = renderer.draw(&example(title, detail))?;
            return renderer.save_preview(&image, path.as_ref());
        }
        [mode, title, detail] if mode == "--show" => {
            let mut overlay = openvr::Overlay::connect()?;
            let renderer = render::Renderer::new(overlay.adapter_index()?)?;
            overlay.submit(renderer.draw(&example(title, detail))?)?;
            let end = Instant::now() + Duration::from_secs(10);
            while Instant::now() < end && !overlay.quit_requested() {
                std::thread::sleep(Duration::from_millis(100));
            }
            return Ok(());
        }
        [] if !io::stdin().is_terminal() => feed::subscribe(BufReader::new(io::stdin()))
            .map_err(|err| format!("reading the calibration prompt: {err}"))?,
        _ => {
            return Err(
                "usage: dangofbt-overlay [--preview FILE.png | --show] TITLE DETAIL".into(),
            );
        }
    };

    let mut overlay = openvr::Overlay::connect()?;
    let renderer = render::Renderer::new(overlay.adapter_index()?)?;
    let mut displayed = None;
    while !overlay.quit_requested() {
        let pending = {
            let slot = feed.lock().expect("overlay input lock");
            let Some((revision, prompt)) = slot.as_ref().and_then(|f| f.latest(Instant::now()))
            else {
                break;
            };
            (displayed != Some(revision)).then(|| (revision, prompt.clone()))
        };
        if let Some((revision, prompt)) = pending {
            let texture = renderer.draw(&prompt)?;
            // Device or font initialization can outlast a cue, including cancellation.
            let current = feed
                .lock()
                .expect("overlay input lock")
                .as_ref()
                .and_then(|f| f.latest(Instant::now()))
                .map(|(id, _)| id);
            if current != Some(revision) {
                continue;
            }
            overlay.submit(texture)?;
            displayed = Some(revision);
        }
        std::thread::park_timeout(Duration::from_millis(100));
    }
    Ok(())
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("SteamVR guidance: {err}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("SteamVR guidance requires Windows and Direct3D 11.");
    std::process::ExitCode::FAILURE
}
