//! One connection per SlimeNRF service. The dext owns the USB interface.
//! Keep Mach rights private to the worker that opened them.

use std::ffi::{c_char, c_void};
use std::ptr;

use super::{Method, UserClient, io};

// DriverKit's kIOReturnUnsupported. The dext maps a stalled HID SET_REPORT
// to this status for legacy receivers with only an interrupt IN endpoint.
const UNSUPPORTED: i32 = 0xe000_02c7_u32.cast_signed();

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    static mach_task_self_: u32;
    fn IOServiceNameMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingServices(port: u32, matching: *mut c_void, iterator: *mut u32) -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    fn IOServiceOpen(service: u32, task: u32, kind: u32, connection: *mut u32) -> i32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IOServiceClose(connection: u32) -> i32;
    fn IOConnectCallStructMethod(
        connection: u32,
        selector: u32,
        input: *const c_void,
        input_size: usize,
        output: *mut c_void,
        output_size: *mut usize,
    ) -> i32;
}

pub(super) struct Connection(u32);

pub(super) struct Services(u32);

impl Services {
    pub(super) fn matching() -> io::Result<Self> {
        // SAFETY: the matching service name is a static NUL-terminated C string.
        let matching = unsafe { IOServiceNameMatching(c"dev.dangovr.dangofbt.SlimeNRF".as_ptr()) };
        if matching.is_null() {
            return Err(io::Error::other("cannot create SlimeNRF service match"));
        }
        let mut iterator = 0;
        // SAFETY: IOKit consumes the dictionary and writes an owned iterator on success.
        let status = unsafe { IOServiceGetMatchingServices(0, matching, &mut iterator) };
        check(status, "IOServiceGetMatchingServices")?;
        Ok(Self(iterator))
    }
}

impl Drop for Services {
    fn drop(&mut self) {
        // SAFETY: this is the sole owner of the matching iterator.
        unsafe { IOObjectRelease(self.0) };
    }
}

impl Iterator for Services {
    type Item = io::Result<Connection>;

    fn next(&mut self) -> Option<Self::Item> {
        // SAFETY: the iterator remains live and each nonzero service is retained.
        let service = unsafe { IOIteratorNext(self.0) };
        if service == 0 {
            return None;
        }
        let mut handle = 0;
        // SAFETY: the service is retained through open, then released exactly once.
        // The out pointer is valid for the call and the task is this process.
        let status = unsafe {
            let result = IOServiceOpen(service, mach_task_self_, 0, &mut handle);
            IOObjectRelease(service);
            result
        };
        Some(check(status, "IOServiceOpen").map(|()| Connection(handle)))
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: only a successful open creates this non-cloneable owner.
        unsafe { IOServiceClose(self.0) };
    }
}

impl UserClient for Connection {
    fn call(&mut self, method: Method, input: &[u8], output: &mut [u8]) -> io::Result<usize> {
        let mut len = output.len();
        let src = if input.is_empty() {
            ptr::null()
        } else {
            input.as_ptr().cast()
        };
        let dst = if output.is_empty() {
            ptr::null_mut()
        } else {
            output.as_mut_ptr().cast()
        };
        // SAFETY: self owns an open connection. Both slices and the in/out count
        // live through this synchronous call, with exact lengths in bytes.
        let status = unsafe {
            IOConnectCallStructMethod(self.0, method as u32, src, input.len(), dst, &mut len)
        };
        if matches!(method, Method::Write) && status == UNSUPPORTED {
            return Err(io::ErrorKind::Unsupported.into());
        }
        check(status, "IOConnectCallStructMethod")?;
        Ok(len)
    }
}

fn check(status: i32, operation: &str) -> io::Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{operation} failed ({status:#010x})"
        )))
    }
}
