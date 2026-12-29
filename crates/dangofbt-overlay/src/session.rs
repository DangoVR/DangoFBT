//! Hidden top-level Win32 window allowing Windows Restart Manager (`RmShutdown`)
//! to gracefully close the headless SteamVR overlay helper during app upgrades.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::{self, JoinHandle, Thread};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetMessageW, GetWindowLongPtrW, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SetTimer,
    SetWindowLongPtrW, TranslateMessage, WM_CLOSE, WM_DESTROY, WM_ENDSESSION, WM_NCCREATE,
    WM_NCDESTROY, WM_QUERYENDSESSION, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_OVERLAPPED,
};
use windows::core::w;

const TIMER_FORCE_EXIT: usize = 1;
const FORCE_EXIT_MS: u32 = 1500;

struct WatcherState {
    ending: Arc<AtomicBool>,
    render_thread: Thread,
    force_exit_ms: u32,
}

/// Watches Windows session / Restart Manager shutdown messages on a dedicated thread.
///
/// Restart Manager classifies a `#![windows_subsystem = "windows"]` process with no
/// top-level `HWND` as `RmUnknownApp`, causing non-force `RmShutdown` to fail. Creating
/// an invisible `WS_OVERLAPPED` top-level window (not `HWND_MESSAGE`) lets Restart
/// Manager classify the overlay as `RmOtherWindow` and shut it down cleanly.
pub(crate) struct SessionWatcher {
    ending: Arc<AtomicBool>,
    hwnd: Option<isize>,
    thread: Option<JoinHandle<()>>,
}

impl SessionWatcher {
    pub(crate) fn start(render_thread: Thread) -> Self {
        Self::start_with_force_exit(render_thread, FORCE_EXIT_MS)
    }

    fn start_with_force_exit(render_thread: Thread, force_exit_ms: u32) -> Self {
        let ending = Arc::new(AtomicBool::new(false));
        let thread_ending = Arc::clone(&ending);
        let (tx, rx) = mpsc::sync_channel::<isize>(1);
        let thread = thread::Builder::new()
            .name("overlay-session".into())
            .spawn(move || run_message_loop(thread_ending, render_thread, force_exit_ms, tx))
            .ok();
        let hwnd = if thread.is_some() {
            rx.recv().ok().filter(|&raw| raw != 0)
        } else {
            None
        };
        Self {
            ending,
            hwnd,
            thread,
        }
    }

    pub(crate) fn is_ending(&self) -> bool {
        self.ending.load(Ordering::Acquire)
    }
}

impl Drop for SessionWatcher {
    fn drop(&mut self) {
        if let Some(raw) = self.hwnd.take() {
            // SAFETY: `raw` is a live top-level HWND created on `self.thread`; posting
            // `WM_CLOSE` is thread-safe and ignored if the window is already gone.
            unsafe {
                let _ = PostMessageW(Some(HWND(raw as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run_message_loop(
    ending: Arc<AtomicBool>,
    render_thread: Thread,
    force_exit_ms: u32,
    ready: mpsc::SyncSender<isize>,
) {
    let class_name = w!("DangoFbtOverlaySession");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wnd_proc),
        lpszClassName: class_name,
        ..Default::default()
    };
    // SAFETY: `class_name` is a static UTF-16 literal and `wnd_proc` is a valid window procedure.
    // Re-registration in the same process simply returns 0 (ERROR_CLASS_ALREADY_EXISTS), which is fine.
    unsafe {
        let _ = RegisterClassW(&wc);
    }

    let mut state = Some(Box::new(WatcherState {
        ending,
        render_thread,
        force_exit_ms,
    }));
    // SAFETY: `class_name` is registered; `&raw mut state` lives through `CreateWindowExW`,
    // and `WM_NCCREATE` moves ownership out of `state` into `GWLP_USERDATA` exactly once.
    let hwnd = match unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name,
            w!("DangoFBT Overlay"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            Some((&raw mut state).cast()),
        )
    } {
        Ok(hwnd) => hwnd,
        Err(_) => {
            let _ = ready.send(0);
            return;
        }
    };

    let _ = ready.send(hwnd.0 as isize);

    let mut msg = MSG::default();
    // SAFETY: Standard Win32 thread message loop for the window created on this thread.
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCCREATE => {
            // SAFETY: `lparam` points to `CREATESTRUCTW` whose `lpCreateParams` is our
            // stack-local `&mut Option<Box<WatcherState>>` for the duration of `CreateWindowExW`.
            unsafe {
                let cs = &*(lparam.0 as *const CREATESTRUCTW);
                let slot = cs.lpCreateParams as *mut Option<Box<WatcherState>>;
                if let Some(state) = slot.as_mut().and_then(Option::take) {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_QUERYENDSESSION => LRESULT(1),
        WM_ENDSESSION => {
            if wparam.0 != 0 {
                // SAFETY: `GWLP_USERDATA` holds our live `WatcherState` until `WM_NCDESTROY`.
                unsafe {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WatcherState;
                    if let Some(state) = ptr.as_ref() {
                        state.ending.store(true, Ordering::Release);
                        state.render_thread.unpark();
                        if state.force_exit_ms > 0 {
                            let _ =
                                SetTimer(Some(hwnd), TIMER_FORCE_EXIT, state.force_exit_ms, None);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_FORCE_EXIT => {
            std::process::exit(0);
        }
        WM_CLOSE => {
            // SAFETY: `hwnd` is this thread's live window.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            // SAFETY: Ends `GetMessageW` on this dedicated watcher thread.
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        WM_NCDESTROY => {
            // SAFETY: Clears `GWLP_USERDATA` and reclaims the single `Box<WatcherState>` allocation.
            unsafe {
                let ptr = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut WatcherState;
                if !ptr.is_null() {
                    drop(Box::from_raw(ptr));
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        // SAFETY: Default handling for all other messages.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        ENDSESSION_CLOSEAPP, IsWindowVisible, SendMessageW,
    };

    #[test]
    fn hidden_top_level_window_accepts_restart_manager_shutdown() {
        let watcher = SessionWatcher::start_with_force_exit(thread::current(), 0);
        let raw_hwnd = watcher.hwnd.expect("session watcher created HWND");
        let hwnd = HWND(raw_hwnd as *mut _);
        assert!(!watcher.is_ending());
        // SAFETY: `hwnd` is alive until `watcher` drops at the end of this test.
        unsafe {
            assert!(!IsWindowVisible(hwnd).as_bool());
            let query = SendMessageW(
                hwnd,
                WM_QUERYENDSESSION,
                Some(WPARAM(0)),
                Some(LPARAM(ENDSESSION_CLOSEAPP as isize)),
            );
            assert_eq!(query.0, 1);
            assert!(!watcher.is_ending());
            let end = SendMessageW(
                hwnd,
                WM_ENDSESSION,
                Some(WPARAM(1)),
                Some(LPARAM(ENDSESSION_CLOSEAPP as isize)),
            );
            assert_eq!(end.0, 0);
        }
        assert!(watcher.is_ending());
        drop(watcher);
    }
}
