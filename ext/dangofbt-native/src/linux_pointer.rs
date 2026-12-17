use std::ffi::CString;

use gtk4::{gdk, glib, prelude::*};
use libloading::os::unix::Library;
use x11::{xinput2 as xi, xlib};

type DisplayPtr = unsafe extern "C" fn(*mut gdk::ffi::GdkDisplay) -> *mut xlib::Display;
type SurfaceId = unsafe extern "C" fn(*mut gdk::ffi::GdkSurface) -> xlib::Window;
type DeviceId = unsafe extern "C" fn(*mut gdk::ffi::GdkDevice) -> i32;

pub(super) fn install() {
    // Native modules register before GTK opens the application's display.
    glib::idle_add_once(|| {
        if gtk4::is_initialized_main_thread()
            && let Some(display) = gdk::Display::default()
            && display.type_().name() == "GdkX11Display"
        {
            let _ = attach(&display);
        }
    });
}

fn attach(display: &gdk::Display) -> Option<()> {
    let gtk = Library::this();
    // SAFETY: The signatures match GTK4's X11 API. The display keeps GTK
    // loaded for as long as its signal handler can call these functions.
    let (xdisplay, surface_id, device_id) = unsafe {
        let get_display = gtk
            .get::<DisplayPtr>(b"gdk_x11_display_get_xdisplay\0")
            .ok()?;
        (
            get_display(display.as_ptr()),
            *gtk.get::<SurfaceId>(b"gdk_x11_surface_get_xid\0").ok()?,
            *gtk.get::<DeviceId>(b"gdk_x11_device_get_id\0").ok()?,
        )
    };
    let (mut opcode, mut first_event, mut first_error) = (0, 0, 0);
    let name = CString::new(format!("_DANGOFBT_POINTER_{}", std::process::id())).ok()?;
    // SAFETY: GTK owns this live X display on the current thread. All outputs
    // are writable and both names are NUL-terminated for the duration of the calls.
    let (atom, root) = unsafe {
        if xlib::XQueryExtension(
            xdisplay,
            c"XInputExtension".as_ptr(),
            &mut opcode,
            &mut first_event,
            &mut first_error,
        ) == 0
        {
            return None;
        }
        (
            xlib::XInternAtom(xdisplay, name.as_ptr(), 0),
            xlib::XDefaultRootWindow(xdisplay),
        )
    };
    display.connect_local("xevent", false, move |args| {
        let handled = || -> Option<bool> {
            let raw = args[1].get::<glib::Pointer>().ok()?;
            // SAFETY: GdkX11Display::xevent borrows an XEvent during synchronous
            // emission. Read the client_message union member only for its tag.
            let message = unsafe {
                let event = raw.cast::<xlib::XEvent>().as_ref()?;
                if event.get_type() != xlib::ClientMessage {
                    return None;
                }
                event.client_message
            };
            if message.message_type != atom || message.format != 32 || message.send_event == 0 {
                return None;
            }
            let display = args[0].get::<gdk::Display>().ok()?;
            let pointer = display.default_seat()?.pointer()?;
            let target = gtk4::Window::list_toplevels().into_iter().any(|widget| {
                let Some(window) = widget.downcast_ref::<gtk4::Window>() else {
                    return false;
                };
                if window.title().as_deref() != Some("DangoFBT") || widget.display() != display {
                    return false;
                }
                window.surface().is_some_and(|surface| {
                    // SAFETY: The surface belongs to the X11 display above.
                    unsafe { surface_id(surface.as_ptr()) == message.window }
                })
            });
            if !target {
                return None;
            }
            // SAFETY: The seat's pointer is a live device on this X11 display.
            let id = unsafe { device_id(pointer.as_ptr()) };
            forward(&display, message, opcode, root, id);
            Some(true)
        };
        Some(handled().unwrap_or(false).to_value())
    });
    Some(())
}

fn forward(
    display: &gdk::Display,
    message: xlib::XClientMessageEvent,
    opcode: i32,
    root: xlib::Window,
    device: i32,
) {
    let [kind, button, x, y, down] = std::array::from_fn(|i| message.data.as_longs()[i] as i32);
    if !matches!(
        (kind, button),
        (xi::XI_Enter | xi::XI_Leave | xi::XI_Motion, 0)
            | (xi::XI_ButtonPress | xi::XI_ButtonRelease, 1 | 4 | 5)
    ) {
        return;
    }
    let mut mask = [if down != 0 { 1u8 << 1 } else { 0 }];
    let buttons = xi::XIButtonState {
        mask_len: 1,
        mask: mask.as_mut_ptr(),
    };
    let time = (glib::monotonic_time() / 1000) as xlib::Time;
    let mut crossing;
    let mut motion;
    let data: glib::Pointer = if matches!(kind, xi::XI_Enter | xi::XI_Leave) {
        crossing = xi::XIEnterEvent {
            _type: xlib::GenericEvent,
            serial: message.serial,
            send_event: 1,
            display: message.display,
            extension: opcode,
            evtype: kind,
            time,
            deviceid: device,
            sourceid: device,
            detail: xi::XINotifyNonlinear,
            root,
            event: message.window,
            event_x: f64::from(x),
            event_y: f64::from(y),
            same_screen: 1,
            buttons,
            ..Default::default()
        };
        std::ptr::from_mut(&mut crossing).cast()
    } else {
        motion = xi::XIDeviceEvent {
            _type: xlib::GenericEvent,
            serial: message.serial,
            send_event: 1,
            display: message.display,
            extension: opcode,
            evtype: kind,
            time,
            deviceid: device,
            sourceid: device,
            detail: button,
            root,
            event: message.window,
            event_x: f64::from(x),
            event_y: f64::from(y),
            buttons,
            ..Default::default()
        };
        std::ptr::from_mut(&mut motion).cast()
    };
    // GDK translates the cookie synchronously into an owned GdkEvent. Nothing
    // is queued on the X server or injected into another application's seat.
    let mut event = xlib::XEvent::from(xlib::XGenericEventCookie {
        type_: xlib::GenericEvent,
        serial: message.serial,
        send_event: 1,
        display: message.display,
        extension: opcode,
        evtype: kind,
        cookie: 0,
        data,
    });
    let raw: glib::Pointer = std::ptr::from_mut(&mut event).cast();
    display.emit_by_name::<bool>("xevent", &[&raw]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc, time::Duration};

    #[test]
    #[ignore = "requires GDK_BACKEND=x11 and an isolated Xvfb"]
    fn x11_dashboard_click_reaches_gtk() {
        gtk4::init().unwrap();
        let display = gdk::Display::default().unwrap();
        assert_eq!(display.type_().name(), "GdkX11Display");
        attach(&display).unwrap();
        let button = gtk4::Button::with_label("Click");
        let clicks = Rc::new(Cell::new(0));
        let seen = Rc::clone(&clicks);
        button.connect_clicked(move |_| seen.set(seen.get() + 1));
        let window = gtk4::Window::builder()
            .title("DangoFBT")
            .decorated(false)
            .default_width(160)
            .default_height(100)
            .child(&button)
            .build();
        window.present();
        let context = glib::MainContext::default();
        while context.iteration(false) {}
        let surface = window.surface().unwrap();
        let gtk = Library::this();
        let name = CString::new(format!("_DANGOFBT_POINTER_{}", std::process::id())).unwrap();
        // SAFETY: Both GTK objects are live X11 instances. XSendEvent copies
        // the initialized ClientMessage before returning to this thread.
        unsafe {
            let xdisplay = gtk
                .get::<DisplayPtr>(b"gdk_x11_display_get_xdisplay\0")
                .unwrap()(display.as_ptr());
            let xid = gtk.get::<SurfaceId>(b"gdk_x11_surface_get_xid\0").unwrap()(surface.as_ptr());
            let atom = xlib::XInternAtom(xdisplay, name.as_ptr(), 1);
            for (kind, button, down) in [(7, 0, 0), (6, 0, 0), (4, 1, 0), (5, 1, 1)] {
                let mut event = xlib::XEvent::from(xlib::XClientMessageEvent {
                    type_: xlib::ClientMessage,
                    serial: 0,
                    send_event: 1,
                    display: xdisplay,
                    window: xid,
                    message_type: atom,
                    format: 32,
                    data: [kind as std::ffi::c_long, button, 80, 50, down].into(),
                });
                assert_ne!(xlib::XSendEvent(xdisplay, xid, 0, 0, &mut event), 0);
            }
            xlib::XFlush(xdisplay);
        }
        let run = glib::MainLoop::new(None, false);
        let stop = run.clone();
        glib::timeout_add_local_once(Duration::from_millis(500), move || stop.quit());
        run.run();
        window.close();
        assert_eq!(clicks.get(), 1);
    }
}
