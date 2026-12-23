//! Little-endian length framing for the desktop `DangoFBTRpc` / `SlimeVRRpc` stream.

use crate::DecodeError;

/// Primary desktop IPC socket name used by DangoFBT.
pub const DESKTOP_IPC_SOCKET_NAME: &str = "DangoFBTRpc";
/// Legacy SlimeVR-compatible desktop IPC socket name.
pub const SLIMEVR_COMPAT_IPC_SOCKET_NAME: &str = "SlimeVRRpc";
/// Subdirectory used when a non-socket file blocks the default Windows endpoint.
pub const WINDOWS_IPC_FALLBACK_DIR: &str = "dangofbt";
/// Legacy Windows fallback subdirectory used by older SlimeVR-Rust builds.
pub const LEGACY_WINDOWS_IPC_FALLBACK_DIR: &str = "slimevr-rust";
/// Maximum total frame length, including the four-byte header.
pub const DESKTOP_IPC_MAX_FRAME_BYTES: usize = 256 * 1024;
const HEADER: usize = 4;

/// Linux abstract name shared across Steam's mount namespace and the desktop.
#[cfg(target_os = "linux")]
pub fn abstract_socket_addr(uid: u32) -> std::io::Result<std::os::unix::net::SocketAddr> {
    use std::os::linux::net::SocketAddrExt;
    std::os::unix::net::SocketAddr::from_abstract_name(format!("{DESKTOP_IPC_SOCKET_NAME}-{uid}"))
}

/// Linux abstract compatibility name matching upstream SlimeVR (`@SlimeVRRpc`).
#[cfg(target_os = "linux")]
pub fn compat_abstract_socket_addr() -> std::io::Result<std::os::unix::net::SocketAddr> {
    use std::os::linux::net::SocketAddrExt;
    std::os::unix::net::SocketAddr::from_abstract_name(SLIMEVR_COMPAT_IPC_SOCKET_NAME)
}

fn total_length(header: [u8; HEADER]) -> Result<usize, DecodeError> {
    let size = u32::from_le_bytes(header) as usize;
    if !(HEADER..=DESKTOP_IPC_MAX_FRAME_BYTES).contains(&size) {
        return Err(DecodeError("desktop IPC frame length out of range"));
    }
    Ok(size)
}

/// Builds the length prefix for writers that send header and payload separately.
pub fn frame_prefix(payload_len: usize) -> Result<[u8; HEADER], DecodeError> {
    if payload_len > DESKTOP_IPC_MAX_FRAME_BYTES - HEADER {
        return Err(DecodeError("desktop IPC frame length out of range"));
    }
    Ok(((payload_len + HEADER) as u32).to_le_bytes())
}

/// Appends one complete frame. An oversized payload leaves `out` unchanged.
pub fn encode(payload: &[u8], out: &mut Vec<u8>) -> Result<(), DecodeError> {
    let prefix = frame_prefix(payload.len())?;
    out.reserve(HEADER + payload.len());
    out.extend_from_slice(&prefix);
    out.extend_from_slice(payload);
    Ok(())
}

/// Borrowed payload slice and remaining unread bytes returned by [`split`].
pub type SplitFrame<'a> = (&'a [u8], &'a [u8]);

/// Splits a complete frame into its borrowed payload and the unread input.
/// Incomplete input returns `Ok(None)` without consuming any bytes.
pub fn split(input: &[u8]) -> Result<Option<SplitFrame<'_>>, DecodeError> {
    let Some((&header, _)) = input.split_first_chunk::<HEADER>() else {
        return Ok(None);
    };
    let size = total_length(header)?;
    Ok(input
        .split_at_checked(size)
        .map(|(frame, rest)| (&frame[HEADER..], rest)))
}

/// Incrementally splits arbitrary byte chunks from one connection.
#[derive(Debug, Default)]
pub struct FrameDecoder {
    prefix: [u8; HEADER],
    prefix_len: usize,
    payload: Vec<u8>,
    remaining: usize,
}

impl FrameDecoder {
    /// Creates an empty decoder for a new stream.
    pub fn new() -> Self {
        Self::default()
    }

    /// Emits complete payloads in order and retains only bytes spanning chunks.
    /// An invalid length invalidates the stream; discard the decoder on error.
    pub fn push(
        &mut self,
        mut input: &[u8],
        mut emit: impl FnMut(&[u8]),
    ) -> Result<(), DecodeError> {
        while !input.is_empty() {
            if self.remaining > 0 {
                let (data, rest) = input.split_at(input.len().min(self.remaining));
                self.payload.extend_from_slice(data);
                self.remaining -= data.len();
                input = rest;
                if self.remaining == 0 {
                    emit(&self.payload);
                    self.payload.clear();
                }
                continue;
            }
            let needed = HEADER - self.prefix_len;
            if input.len() < needed || self.prefix_len != 0 {
                let len = needed.min(input.len());
                self.prefix[self.prefix_len..][..len].copy_from_slice(&input[..len]);
                self.prefix_len += len;
                input = &input[len..];
                if self.prefix_len != HEADER {
                    return Ok(());
                }
                self.prefix_len = 0;
            } else if let Some((&prefix, rest)) = input.split_first_chunk::<HEADER>() {
                self.prefix = prefix;
                input = rest;
            }
            let size = total_length(self.prefix)? - HEADER;
            if let Some((payload, rest)) = input.split_at_checked(size) {
                emit(payload);
                input = rest;
            } else {
                self.payload.extend_from_slice(input);
                self.remaining = size - input.len();
                return Ok(());
            }
        }
        Ok(())
    }

    /// Reports a stream ending in the middle of a header or payload.
    pub fn finish(self) -> Result<(), DecodeError> {
        if self.prefix_len > 0 || self.remaining > 0 {
            return Err(DecodeError("truncated desktop IPC frame"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_golden_frames_at_every_chunk_boundary() {
        let bytes = b"\x07\0\0\0abc\x04\0\0\0\x06\0\0\0de";
        let mut encoded = Vec::new();
        for body in [b"abc".as_slice(), b"", b"de"] {
            encode(body, &mut encoded).unwrap();
        }
        assert_eq!(encoded, bytes);
        assert_eq!(
            split(bytes).unwrap(),
            Some((b"abc".as_slice(), &bytes[7..]))
        );
        assert_eq!(split(&bytes[..6]).unwrap(), None);
        for chunk in 1..=bytes.len() {
            let mut decoder = FrameDecoder::new();
            let mut payloads = Vec::new();
            for part in bytes.chunks(chunk) {
                decoder
                    .push(part, |payload| payloads.push(payload.to_vec()))
                    .unwrap();
            }
            decoder.finish().unwrap();
            assert_eq!(payloads, [b"abc".to_vec(), Vec::new(), b"de".to_vec()]);
        }
    }

    #[test]
    fn validates_total_length_before_buffering_payload() {
        let mut decoder = FrameDecoder::new();
        assert_eq!(
            frame_prefix(DESKTOP_IPC_MAX_FRAME_BYTES - 4).unwrap(),
            [0, 0, 4, 0]
        );
        assert!(frame_prefix(DESKTOP_IPC_MAX_FRAME_BYTES - 3).is_err());
        assert!(split(&[3, 0, 0, 0]).is_err());
        assert!(
            decoder
                .push(&[1, 0, 4, 0], |_| panic!("oversized frame emitted"))
                .is_err()
        );
        let mut decoder = FrameDecoder::new();
        decoder
            .push(&[7, 0, 0, 0, b'a'], |_| panic!("truncated frame emitted"))
            .unwrap();
        assert!(decoder.finish().is_err());
    }
}
