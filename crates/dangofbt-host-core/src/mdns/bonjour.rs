//! System DNS-SD. Handles and callbacks stay on the calling thread.
#![allow(
    unsafe_code,
    reason = "Narrow interface to Apple's DNS-SD shim in bonjour.c"
)]
use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};
use std::ptr::{self, NonNull};

use super::{Announcement, Resolved};

const MAX_IPV6: usize = 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct Service {
    name: [u8; 64],
    ip: [u8; 4],
    port: u16,
    slot: u8,
    ipv6: [[u8; 16]; MAX_IPV6],
    scope: [u32; MAX_IPV6],
    txt_len: u16,
    txt: [u8; 1300],
}

impl Service {
    const EMPTY: Self = Self {
        name: [0; 64],
        ip: [0; 4],
        port: 0,
        slot: 0,
        ipv6: [[0; 16]; MAX_IPV6],
        scope: [0; MAX_IPV6],
        txt_len: 0,
        txt: [0; 1300],
    };

    fn append(&self, results: &mut Vec<Resolved>) {
        let Ok(name) = CStr::from_bytes_until_nul(&self.name) else {
            return;
        };
        let Ok(name) = name.to_str() else { return };
        let Some(txt) = self
            .txt
            .get(..usize::from(self.txt_len))
            .and_then(properties)
        else {
            return;
        };
        let mut add = |address| {
            results.push(Resolved {
                instance: name.into(),
                address,
                txt: txt.clone(),
                slot: self.slot,
            })
        };
        if self.ip != [0; 4] {
            add(SocketAddr::from((Ipv4Addr::from(self.ip), self.port)))
        }
        for (ipv6, scope) in self.ipv6.iter().zip(self.scope) {
            if *ipv6 != [0; 16] {
                add(SocketAddr::V6(SocketAddrV6::new(
                    Ipv6Addr::from(*ipv6),
                    self.port,
                    0,
                    scope,
                )))
            }
        }
    }
}

// DNS-SD keys are case insensitive. Preserve binary values and embedded '='.
fn properties(mut wire: &[u8]) -> Option<BTreeMap<String, Vec<u8>>> {
    let mut txt = BTreeMap::new();
    while let Some((&len, rest)) = wire.split_first() {
        let (field, next) = rest.split_at_checked(usize::from(len))?;
        wire = next;
        let mut parts = field.splitn(2, |&b| b == b'=');
        let key = parts.next()?;
        if key.is_empty() || !key.iter().all(|b| (32..=126).contains(b)) {
            continue;
        }
        txt.entry(std::str::from_utf8(key).ok()?.to_ascii_lowercase())
            .or_insert_with(|| parts.next().unwrap_or_default().to_vec());
    }
    Some(txt)
}

unsafe extern "C" {
    fn dango_bonjour_open(out: *mut *mut c_void) -> i32;
    fn dango_bonjour_add(
        session: *mut c_void,
        interface: u32,
        kind: *const c_char,
        name: *const c_char,
        port: u16,
        txt: *const u8,
        length: u16,
        prefix: *const c_char,
        slot: u8,
        ipv6: bool,
    ) -> i32;
    fn dango_bonjour_poll(session: *mut c_void, out: *mut Service, capacity: usize) -> i32;
    fn dango_bonjour_close(session: *mut c_void);
}

pub struct Connection {
    session: NonNull<c_void>,
    buffer: Box<[Service]>,
}

fn error(code: i32) -> io::Error {
    io::Error::other(format!("Bonjour error {code}"))
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connection").finish_non_exhaustive()
    }
}

impl Connection {
    pub fn new() -> io::Result<Self> {
        let mut ptr = ptr::null_mut();
        // SAFETY: The slot is writable. A successful call transfers exclusive ownership.
        let code = unsafe { dango_bonjour_open(&raw mut ptr) };
        let session = NonNull::new(ptr).ok_or_else(|| error(code))?;
        Ok(Self {
            session,
            buffer: vec![Service::EMPTY; 64].into_boxed_slice(),
        })
    }

    pub fn open(kind: &str, advert: Option<&Announcement>, browse: bool) -> io::Result<Self> {
        let mut conn = Self::new()?;
        conn.add(kind, advert, browse.then_some(c""), 0, 0, true)?;
        Ok(conn)
    }

    pub fn add(
        &mut self,
        kind: &str,
        advert: Option<&Announcement>,
        prefix: Option<&CStr>,
        slot: u8,
        interface: u32,
        ipv6: bool,
    ) -> io::Result<()> {
        let kind = CString::new(kind.trim_end_matches(".local.").trim_end_matches('.'))?;
        let name = advert
            .map(|a| CString::new(a.instance.as_str()))
            .transpose()?;
        let mut txt = Vec::new();
        if let Some(advert) = advert {
            for (k, v) in &advert.txt {
                let field = format!("{k}={v}");
                let n = u8::try_from(field.len()).map_err(io::Error::other)?;
                txt.push(n);
                txt.extend_from_slice(field.as_bytes());
            }
        }
        let length = u16::try_from(txt.len()).map_err(io::Error::other)?;
        // SAFETY: All strings are NUL-terminated or null. DNS-SD copies their
        // contents and the length-delimited TXT record before returning.
        let code = unsafe {
            dango_bonjour_add(
                self.session.as_ptr(),
                interface,
                kind.as_ptr(),
                name.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
                advert.map_or(0, |a| a.port),
                if txt.is_empty() {
                    ptr::null()
                } else {
                    txt.as_ptr()
                },
                length,
                prefix.map_or(ptr::null(), CStr::as_ptr),
                slot,
                ipv6,
            )
        };
        if code == 0 { Ok(()) } else { Err(error(code)) }
    }

    pub fn snapshot(&mut self) -> io::Result<Vec<Resolved>> {
        // SAFETY: The session is live and exclusive. The adapter writes at most
        // buffer.len() matching repr(C) values and never retains this pointer.
        let count = unsafe {
            dango_bonjour_poll(
                self.session.as_ptr(),
                self.buffer.as_mut_ptr(),
                self.buffer.len(),
            )
        };
        let mut results = Vec::new();
        for service in self
            .buffer
            .get(..count as usize)
            .ok_or_else(|| error(count))?
        {
            service.append(&mut results);
        }
        Ok(results)
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: We own the only handle. Callbacks can only run during snapshot().
        unsafe { dango_bonjour_close(self.session.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_txt_and_both_address_families_survive_resolution() {
        let mut svc = Service {
            port: 21120,
            ip: [10, 0, 0, 3],
            ..Service::EMPTY
        };
        svc.ipv6[0] = "fe80::42".parse::<Ipv6Addr>().unwrap().octets();
        svc.scope[0] = 8;
        svc.ipv6[1] = "2001:db8::42".parse::<Ipv6Addr>().unwrap().octets();
        let txt = b"\x04FP=a\x05bin=\xff\x04fp=b\x04k==z";
        svc.txt[..txt.len()].copy_from_slice(txt);
        svc.txt_len = txt.len() as u16;
        let mut rows = Vec::new();
        svc.append(&mut rows);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].txt["fp"], b"a");
        assert_eq!(rows[1].txt["bin"], [255]);
        assert_eq!(rows[1].txt["k"], b"=z");
        assert_eq!(rows[1].address.to_string(), "[fe80::42%8]:21120");
        assert_eq!(rows[2].address.to_string(), "[2001:db8::42]:21120");
        assert!(properties(b"\x04ab").is_none());
    }
}
