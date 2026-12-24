use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GW_OWNER, GWL_EXSTYLE, GWL_STYLE, GetWindow, GetWindowLongW,
    GetWindowThreadProcessId, InternalGetWindowText, SMTO_ABORTIFHUNG, SMTO_ERRORONEXIT, SW_HIDE,
    SW_SHOWMINNOACTIVE, SW_SHOWNA, SW_SHOWNOACTIVATE, SendMessageTimeoutW, ShowWindowAsync,
    WM_NULL, WS_EX_NOREDIRECTIONBITMAP, WS_MINIMIZE, WS_VISIBLE,
};
use windows::core::w;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Visibility {
    visible: bool,
    minimized: bool,
}

impl Visibility {
    fn read(hwnd: HWND) -> Self {
        // SAFETY: GetWindowLongW reads both bits in one snapshot without messaging the UI thread.
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
        Self {
            visible: style & WS_VISIBLE.0 != 0,
            minimized: style & WS_MINIMIZE.0 != 0,
        }
    }

    fn showing(self) -> bool {
        self.visible && !self.minimized
    }
}

fn process_id(hwnd: HWND) -> u32 {
    let mut pid = 0;
    // SAFETY: pid is writable for the duration of the call.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

fn main_window(pid: u32) -> Option<HWND> {
    let mut after = None;
    let mut hidden = None;
    // SAFETY: Win32 validates the handles. InternalGetWindowText copies the stored caption into
    // the supplied buffer without sending WM_GETTEXT to our own potentially exiting UI thread.
    unsafe {
        while let Ok(hwnd) = FindWindowExW(None, after, w!("NshWindow"), None) {
            after = Some(hwnd);
            // NSH's hidden composition host shares the main window's class, title and PID.
            if process_id(hwnd) != pid
                || GetWindow(hwnd, GW_OWNER).is_ok()
                || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP.0 != 0
            {
                continue;
            }
            let mut title = [0; 10];
            let len = InternalGetWindowText(hwnd, &mut title) as usize;
            if &title[..len] != w!("DangoFBT").as_wide() {
                continue;
            }
            let state = Visibility::read(hwnd);
            if state.visible || state.minimized {
                return Some(hwnd);
            }
            hidden = Some(hwnd);
        }
    }
    hidden
}

fn flush_window_requests(hwnd: HWND, timeout_ms: u32) -> bool {
    // SAFETY: WM_NULL carries no pointers. Bound the wait if the UI is shutting down.
    unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_NULL,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            timeout_ms,
            None,
        )
        .0 != 0
    }
}

pub(super) struct WindowRestore(Option<(HWND, u32, Visibility)>);

impl WindowRestore {
    pub(super) fn open() -> Self {
        Self::open_for_pid(std::process::id())
    }

    fn open_for_pid(pid: u32) -> Self {
        let Some(hwnd) = main_window(pid) else {
            return Self(None);
        };
        // Let an immediately preceding async hide/minimize reach the window before sampling it.
        flush_window_requests(hwnd, 100);
        let prior = Visibility::read(hwnd);
        if prior.showing() {
            return Self(None);
        }
        let show = if prior.minimized {
            SW_SHOWNOACTIVATE
        } else {
            SW_SHOWNA
        };
        // SAFETY: the request carries no pointers and runs on the window's own thread.
        let posted = unsafe { ShowWindowAsync(hwnd, show) }.as_bool();
        if posted {
            // Ask a quiet desktop window to emit a fresh frame once restored so WGC does not stall.
            // SAFETY: InvalidateRect asynchronously marks the client area dirty without waiting.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
        Self(posted.then_some((hwnd, pid, prior)))
    }
}

impl Drop for WindowRestore {
    fn drop(&mut self) {
        let Some((hwnd, pid, prior)) = self.0 else {
            return;
        };
        if process_id(hwnd) != pid {
            return;
        }
        let current = Visibility::read(hwnd);
        // A different non-showing state is a manual change. An unchanged state can still
        // have our show queued, so enqueue its inverse even on an immediate tab exit.
        if !current.showing() && current != prior {
            return;
        }
        // SAFETY: these scalar requests never wait for the UI thread joining the supervisor.
        unsafe {
            if prior.minimized {
                let _ = ShowWindowAsync(hwnd, SW_SHOWMINNOACTIVE);
            }
            if !prior.visible {
                let _ = ShowWindowAsync(hwnd, SW_HIDE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, HWND_BOTTOM, IsIconic, IsWindowVisible, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SetWindowPos, ShowWindow,
    };

    #[test]
    #[ignore = "set DANGOFBT_DESKTOP_PID to an isolated visible packaged DangoFBT.exe"]
    fn restores_live_dangofbt_window_without_activation() {
        let pid: u32 = std::env::var("DANGOFBT_DESKTOP_PID")
            .unwrap()
            .parse()
            .unwrap();
        let mut main = None;
        let mut host = None;
        let mut after = None;
        // SAFETY: the test controls the isolated process's windows; titles are static strings.
        unsafe {
            while let Ok(hwnd) = FindWindowExW(None, after, w!("NshWindow"), w!("DangoFBT")) {
                after = Some(hwnd);
                if process_id(hwnd) == pid && GetWindow(hwnd, GW_OWNER).is_err() {
                    if IsWindowVisible(hwnd).as_bool() {
                        main = Some(hwnd);
                    } else {
                        host = Some(hwnd);
                    }
                }
            }
            let hwnd = main.expect("visible DangoFBT main window");
            let host = host.expect("hidden NSH composition host");
            assert!(!IsIconic(hwnd).as_bool());
            SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
            .unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
            let expect = |visible, minimized| {
                let deadline = Instant::now() + Duration::from_secs(2);
                assert!(flush_window_requests(hwnd, 1500), "NSH stopped responding");
                loop {
                    assert!(!IsWindowVisible(host).as_bool(), "NSH host became visible");
                    assert_ne!(GetForegroundWindow(), hwnd, "DangoFBT took focus");
                    let state = (IsWindowVisible(hwnd).as_bool(), IsIconic(hwnd).as_bool());
                    if state == (visible, minimized) {
                        break;
                    }
                    assert!(Instant::now() < deadline, "unexpected main state {state:?}");
                    std::thread::sleep(Duration::from_millis(5));
                }
            };
            expect(true, true);
            let foreground = GetForegroundWindow();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            drop(WindowRestore::open_for_pid(pid));
            expect(true, false);

            for (command, visible, minimized) in
                [(SW_SHOWMINNOACTIVE, true, true), (SW_HIDE, false, false)]
            {
                let _ = ShowWindow(hwnd, command);
                expect(visible, minimized);
                let tab = WindowRestore::open_for_pid(pid);
                expect(true, false);
                drop(tab);
                drop(WindowRestore::open_for_pid(pid));
                let reopened = WindowRestore::open_for_pid(pid);
                expect(true, false);
                drop(reopened);
                expect(visible, minimized);
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }

            let _ = ShowWindow(hwnd, SW_HIDE);
            let tab = WindowRestore::open_for_pid(pid);
            expect(true, false);
            let _ = ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
            drop(tab);
            expect(true, true);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            expect(true, false);
            assert_eq!(GetForegroundWindow(), foreground);
        }
    }
}
