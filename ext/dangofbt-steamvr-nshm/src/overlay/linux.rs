use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

use gtk4::{gdk, glib, prelude::*};
use libloading::os::unix::Library;

pub(super) struct WindowRestore;

// A close and reopen can both arrive before GTK dispatches the first idle callback.
static ACTIVE: AtomicBool = AtomicBool::new(false);

impl WindowRestore {
    pub(super) fn open() -> Self {
        ACTIVE.store(true, Ordering::Release);
        glib::idle_add_once(sync_window);
        Self
    }
}

impl Drop for WindowRestore {
    fn drop(&mut self) {
        ACTIVE.store(false, Ordering::Release);
        glib::idle_add_once(sync_window);
    }
}

enum Previous {
    Hidden,
    Minimized,
}

fn sync_window() {
    thread_local! {
        static RESTORE: Cell<Option<(glib::WeakRef<gtk4::Window>, Previous)>> = const { Cell::new(None) };
    }
    if !gtk4::is_initialized_main_thread() {
        return;
    }
    let previous = RESTORE.take();
    if ACTIVE.load(Ordering::Acquire) {
        RESTORE.set(previous.or_else(show_window));
    } else if let Some((window, state)) = previous
        && let Some(window) = window.upgrade()
    {
        match state {
            Previous::Hidden => window.set_visible(false),
            Previous::Minimized => window.minimize(),
        }
    }
}

fn show_window() -> Option<(glib::WeakRef<gtk4::Window>, Previous)> {
    let display = gdk::Display::default()?;
    if display.type_().name() != "GdkX11Display" {
        return None;
    }
    let window = gtk4::Window::list_toplevels()
        .into_iter()
        // NSH's hidden ApplicationWindow and the declared <Window> share the app title.
        .filter(|widget| !widget.is::<gtk4::ApplicationWindow>() && widget.display() == display)
        .filter_map(|widget| widget.downcast::<gtk4::Window>().ok())
        .find(|window| window.title().as_deref() == Some("DangoFBT"))?;
    let state = if !window.is_visible() {
        WidgetExt::realize(&window);
        Previous::Hidden
    } else if minimized(&window) {
        Previous::Minimized
    } else {
        return None;
    };

    // A zero _NET_WM_USER_TIME asks the WM to map without taking input focus.
    let surface = window.surface()?;
    type SetUserTime = unsafe extern "C" fn(*mut gdk::ffi::GdkSurface, u32);
    // SAFETY: GTK owns this live X11 toplevel and exports this signature on X11.
    unsafe {
        let set_user_time = Library::this()
            .get::<SetUserTime>(b"gdk_x11_surface_set_user_time\0")
            .ok()?;
        set_user_time(surface.as_ptr(), 0);
    }
    match state {
        Previous::Hidden => window.set_visible(true),
        Previous::Minimized => window.unminimize(),
    }
    Some((window.downgrade(), state))
}

fn minimized(window: &gtk4::Window) -> bool {
    window
        .surface()
        .and_then(|surface| surface.downcast::<gdk::Toplevel>().ok())
        .is_some_and(|top| top.state().contains(gdk::ToplevelState::MINIMIZED))
}

#[cfg(test)]
mod tests {
    use super::super::OverlayProcess;
    use std::{
        process::Command,
        time::{Duration, Instant},
    };

    use super::*;

    fn dispatch() {
        let run = glib::MainLoop::new(None, false);
        let stop = run.clone();
        glib::timeout_add_local_once(Duration::from_millis(150), move || stop.quit());
        run.run();
    }

    #[test]
    #[ignore = "requires GDK_BACKEND=x11 and an isolated Xvfb with xfwm4"]
    fn x11_dashboard_restores_desktop_window() {
        gtk4::init().unwrap();
        let host = gtk4::ApplicationWindow::builder().title("DangoFBT").build();
        let window = gtk4::Window::builder().title("DangoFBT").build();
        let other = gtk4::Window::builder().title("Other").build();
        window.set_visible(true);
        dispatch();
        other.set_visible(true);
        dispatch();
        assert!(other.is_active());

        let tab = WindowRestore::open();
        dispatch();
        assert!(other.is_active());
        window.set_visible(false);
        drop(tab);
        dispatch();
        assert!(!window.is_visible());

        drop(WindowRestore::open());
        dispatch();
        assert!(!window.is_visible());
        let tab = WindowRestore::open();
        dispatch();
        assert!(window.is_mapped() && other.is_active());
        drop(tab);
        let tab = WindowRestore::open();
        dispatch();
        assert!(window.is_mapped() && other.is_active());
        drop(tab);
        dispatch();
        assert!(!window.is_visible());

        window.set_visible(true);
        dispatch();
        window.minimize();
        dispatch();
        assert!(minimized(&window) && other.is_active());
        let mut helper = OverlayProcess::spawn(Command::new("cat")).unwrap();
        let mut select = |open: bool| {
            let event = dangofbt_overlay::ClientEvent::<String>::Dashboard {
                dashboard_open: open,
            };
            helper
                .send(format!("{}\n", serde_json::to_string(&event).unwrap()).as_bytes())
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                helper.receive(|_| panic!("unexpected click")).unwrap();
                dispatch();
                if minimized(&window) != open {
                    break;
                }
                assert!(Instant::now() < deadline, "dashboard change not applied");
            }
            assert!(window.is_visible() && other.is_active());
            assert!(!host.is_visible());
        };
        select(true);
        select(false);
        select(true);
        drop(helper);
        dispatch();
        assert!(window.is_visible() && minimized(&window));
        host.close();
        other.close();
        window.close();
    }
}
