//! High-resolution Windows waitable-timer wake primitive for the 500 Hz solver loop.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::null;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use windows_sys::Win32::Foundation::{HANDLE, WAIT_FAILED};
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateEventW, CreateWaitableTimerExW, INFINITE,
    SetEvent, SetWaitableTimer, TIMER_ALL_ACCESS, WaitForMultipleObjects,
};

// Windows rounds a condition-variable timeout up to whole milliseconds on a 2 ms pose grid.
/// High-resolution solver deadline waiter backed by a Windows waitable timer and auto-reset event.
#[derive(Debug)]
pub struct SolverWake {
    handles: Option<[OwnedHandle; 2]>,
    armed: AtomicBool,
    fallback: Condvar,
}

impl Default for SolverWake {
    fn default() -> Self {
        Self {
            handles: handles(),
            armed: AtomicBool::new(false),
            fallback: Condvar::new(),
        }
    }
}

fn handles() -> Option<[OwnedHandle; 2]> {
    // SAFETY: unnamed, auto-reset objects. Each non-null result transfers one owned handle.
    unsafe {
        let timer = CreateWaitableTimerExW(
            null(),
            null(),
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
            TIMER_ALL_ACCESS,
        );
        if timer == 0 {
            return None;
        }
        let timer = OwnedHandle::from_raw_handle(timer as _);
        let event = CreateEventW(null(), 0, 0, null());
        (event != 0).then(|| [OwnedHandle::from_raw_handle(event as _), timer])
    }
}

impl SolverWake {
    // All notifiers hold the admission mutex. The event remembers a wake between unlock and wait.
    /// Wakes a waiting solver thread immediately.
    pub fn notify_one(&self) {
        if let Some([event, _]) = &self.handles
            && self.armed.swap(false, Ordering::Relaxed)
        {
            // SAFETY: the event lives for the duration of the borrow.
            unsafe { SetEvent(event.as_raw_handle() as HANDLE) };
        } else {
            self.fallback.notify_one();
        }
    }

    /// Releases `guard`, waits up to `delay` or until [`Self::notify_one`], and relocks `mutex`.
    pub fn wait<'a, T>(
        &self,
        mutex: &'a Mutex<T>,
        guard: MutexGuard<'a, T>,
        delay: Duration,
    ) -> MutexGuard<'a, T> {
        let due = -(delay.as_nanos().div_ceil(100) as i64);
        if let Some([event, timer]) = &self.handles {
            let pair = [
                event.as_raw_handle() as HANDLE,
                timer.as_raw_handle() as HANDLE,
            ];
            // SAFETY: negative due time is relative in 100 ns units. No callback or periodic rearm.
            if unsafe { SetWaitableTimer(pair[1], &due, 0, None, null(), 0) } != 0 {
                self.armed.store(true, Ordering::Relaxed);
                drop(guard);
                // SAFETY: both handles are live and only the solver waits on them.
                let result = unsafe { WaitForMultipleObjects(2, pair.as_ptr(), 0, INFINITE) };
                assert_ne!(
                    result,
                    WAIT_FAILED,
                    "solver wait: {}",
                    std::io::Error::last_os_error()
                );
                let guard = mutex.lock().expect("admission lock poisoned");
                self.armed.store(false, Ordering::Relaxed);
                return guard;
            }
        }
        self.fallback
            .wait_timeout(guard, delay)
            .expect("admission lock poisoned")
            .0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ingress_interrupts_an_idle_deadline_and_rearming_still_times_out() {
        for wake in [
            SolverWake::default(),
            SolverWake {
                handles: None,
                ..Default::default()
            },
        ] {
            let pending = Mutex::new(false);
            let guard = pending.lock().unwrap();
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let mut input = pending.lock().unwrap();
                    *input = true;
                    wake.notify_one();
                });
                let start = std::time::Instant::now();
                let mut guard = guard;
                while !*guard {
                    guard = wake.wait(&pending, guard, Duration::from_secs(5));
                }
                assert!(start.elapsed() < Duration::from_secs(4));
                let _guard = wake.wait(&pending, guard, Duration::from_millis(5));
            });
        }
    }
}
