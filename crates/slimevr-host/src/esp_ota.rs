//! ArduinoOTA upload client: UDP invitation followed by a reverse TCP connection.

use std::fmt;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::thread;
use std::time::{Duration, Instant};

/// UDP invitation port used by SlimeVR trackers.
pub const OTA_PORT: u16 = 8266;
const CHUNK_SIZE: usize = 1024;
const INVITE_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const CHUNK_TIMEOUT: Duration = Duration::from_secs(5);
const FINAL_TIMEOUT: Duration = Duration::from_secs(10);
const SLIMEVR_OTA_PASSWORD: &str = "SlimeVR-OTA";

/// Failure to transfer or verify an ArduinoOTA firmware image.
#[derive(Debug)]
#[non_exhaustive]
pub enum OtaError {
    /// Socket or transfer I/O failed.
    Io(io::Error),
    /// The device did not accept the invitation or the legacy authentication response.
    InvitationRejected,
    /// The device did not acknowledge the expected byte count for a chunk.
    InvalidChunkAck,
    /// The device never sent the final `OK` that confirms it verified the image.
    MissingFinalAck,
}

impl fmt::Display for OtaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "OTA I/O failed: {error}"),
            Self::InvitationRejected => f.write_str("device did not accept the OTA invitation"),
            Self::InvalidChunkAck => f.write_str("invalid OTA chunk acknowledgement"),
            Self::MissingFinalAck => f.write_str("missing final OTA OK acknowledgement"),
        }
    }
}

impl std::error::Error for OtaError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for OtaError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Uploads to `device` (normally UDP port [`OTA_PORT`]) over a device-initiated TCP connection.
///
/// Supports plain ArduinoOTA and the legacy MD5 challenge used by SlimeVR firmware.
/// The progress callback receives `(acknowledged_bytes, total_bytes)`; the final update
/// is withheld until the device confirms it verified the image.
///
/// # Errors
///
/// Returns an error if the invitation is rejected, the transfer fails, or the
/// final TCP acknowledgement is missing.
pub fn upload_firmware(
    device: SocketAddr,
    firmware: &[u8],
    mut on_progress: impl FnMut(usize, usize),
) -> Result<(), OtaError> {
    let bind = match device {
        SocketAddr::V4(_) => SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
        SocketAddr::V6(_) => SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)),
    };
    let udp = UdpSocket::bind(bind)?;
    udp.connect(device)?;
    udp.set_read_timeout(Some(INVITE_TIMEOUT))?;

    let mut local = udp.local_addr()?;
    local.set_port(0);
    let listener = TcpListener::bind(local)?;
    let callback_port = listener.local_addr()?.port();
    let digest = md5(firmware);
    let size = firmware.len();
    udp.send(format!("0 {callback_port} {size} {digest}\n").as_bytes())?;
    accept_invitation(&udp, device, callback_port, digest)?;

    let mut stream = accept_callback(listener, device)?;
    stream.set_nodelay(true)?;
    stream.set_write_timeout(Some(CHUNK_TIMEOUT))?;
    stream.set_read_timeout(Some(CHUNK_TIMEOUT))?;
    on_progress(0, size);

    let mut bytes_sent = 0;
    for chunk in firmware.chunks(CHUNK_SIZE) {
        stream.write_all(chunk)?;
        bytes_sent += chunk.len();
        let is_last = bytes_sent == size;
        let mut expected = [b'0'; 4];
        let mut cursor = expected.len();
        let mut count = chunk.len();
        while count != 0 {
            cursor -= 1;
            expected[cursor] += (count % 10) as u8;
            count /= 10;
        }
        // ArduinoOTA writes an unterminated decimal count. Read exactly its digits
        // so an "OK" coalesced into the same TCP segment remains available.
        let mut ack = [0; 4];
        let ack = &mut ack[cursor..];
        read_ack(&mut stream, ack, is_last)?;
        if ack != &expected[cursor..] {
            return Err(OtaError::InvalidChunkAck);
        }
        if !is_last {
            on_progress(bytes_sent, size);
        }
    }

    stream.set_read_timeout(Some(FINAL_TIMEOUT))?;
    let mut final_ack = [0; 2];
    read_ack(&mut stream, &mut final_ack, true)?;
    if &final_ack != b"OK" {
        return Err(OtaError::MissingFinalAck);
    }
    on_progress(size, size);
    Ok(())
}

fn accept_invitation(
    udp: &UdpSocket,
    device: SocketAddr,
    callback_port: u16,
    digest: Md5,
) -> Result<(), OtaError> {
    let mut reply = [0; 128];
    let len = udp.recv(&mut reply)?;
    let reply_bytes = reply[..len].trim_ascii();
    if reply_bytes == b"OK" {
        return Ok(());
    }
    let nonce = reply_bytes
        .strip_prefix(b"AUTH ")
        .filter(|text| text.len() == 32 && text.iter().all(u8::is_ascii_hexdigit))
        .and_then(|text| std::str::from_utf8(text).ok())
        .ok_or(OtaError::InvitationRejected)?;
    let client_nonce = md5(format!("{device}:{callback_port}:{digest}:{nonce}").as_bytes());
    let password_hash = md5(SLIMEVR_OTA_PASSWORD.as_bytes());
    let response = md5(format!("{password_hash}:{nonce}:{client_nonce}").as_bytes());
    udp.send(format!("200 {client_nonce} {response}\n").as_bytes())?;
    let len = udp.recv(&mut reply)?;
    if reply[..len].trim_ascii() != b"OK" {
        return Err(OtaError::InvitationRejected);
    }
    Ok(())
}

fn accept_callback(listener: TcpListener, device: SocketAddr) -> io::Result<TcpStream> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    while Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, peer)) if peer.ip() == device.ip() => {
                stream.set_nonblocking(false)?;
                return Ok(stream);
            }
            Ok(_) => (),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "waiting for OTA TCP callback",
    ))
}

fn read_ack(
    stream: &mut TcpStream,
    bytes: &mut [u8],
    is_final_chunk: bool,
) -> Result<(), OtaError> {
    match stream.read_exact(bytes) {
        Ok(()) => Ok(()),
        Err(error)
            if is_final_chunk
                && matches!(
                    error.kind(),
                    io::ErrorKind::UnexpectedEof
                        | io::ErrorKind::ConnectionReset
                        | io::ErrorKind::ConnectionAborted
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::WouldBlock
                ) =>
        {
            Err(OtaError::MissingFinalAck)
        }
        Err(error) => Err(error.into()),
    }
}

#[derive(Clone, Copy)]
struct Md5([u8; 16]);

impl fmt::Display for Md5 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

// RFC 1321; MD5 is the wire checksum, not an image signature.
fn md5(data: &[u8]) -> Md5 {
    const K: [u32; 64] = [
        0xd76a_a478,
        0xe8c7_b756,
        0x2420_70db,
        0xc1bd_ceee,
        0xf57c_0faf,
        0x4787_c62a,
        0xa830_4613,
        0xfd46_9501,
        0x6980_98d8,
        0x8b44_f7af,
        0xffff_5bb1,
        0x895c_d7be,
        0x6b90_1122,
        0xfd98_7193,
        0xa679_438e,
        0x49b4_0821,
        0xf61e_2562,
        0xc040_b340,
        0x265e_5a51,
        0xe9b6_c7aa,
        0xd62f_105d,
        0x0244_1453,
        0xd8a1_e681,
        0xe7d3_fbc8,
        0x21e1_cde6,
        0xc337_07d6,
        0xf4d5_0d87,
        0x455a_14ed,
        0xa9e3_e905,
        0xfcef_a3f8,
        0x676f_02d9,
        0x8d2a_4c8a,
        0xfffa_3942,
        0x8771_f681,
        0x6d9d_6122,
        0xfde5_380c,
        0xa4be_ea44,
        0x4bde_cfa9,
        0xf6bb_4b60,
        0xbebf_bc70,
        0x289b_7ec6,
        0xeaa1_27fa,
        0xd4ef_3085,
        0x0488_1d05,
        0xd9d4_d039,
        0xe6db_99e5,
        0x1fa2_7cf8,
        0xc4ac_5665,
        0xf429_2244,
        0x432a_ff97,
        0xab94_23a7,
        0xfc93_a039,
        0x655b_59c3,
        0x8f0c_cc92,
        0xffef_f47d,
        0x8584_5dd1,
        0x6fa8_7e4f,
        0xfe2c_e6e0,
        0xa301_4314,
        0x4e08_11a1,
        0xf753_7e82,
        0xbd3a_f235,
        0x2ad7_d2bb,
        0xeb86_d391,
    ];
    const SHIFT: [[u32; 4]; 4] = [
        [7, 12, 17, 22],
        [5, 9, 14, 20],
        [4, 11, 16, 23],
        [6, 10, 15, 21],
    ];

    let mut state = [0x6745_2301_u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    let (blocks, remainder) = data.as_chunks::<64>();
    let mut tail = [0; 128];
    tail[..remainder.len()].copy_from_slice(remainder);
    tail[remainder.len()] = 0x80;
    let end = if remainder.len() < 56 { 64 } else { 128 };
    tail[end - 8..end].copy_from_slice(&(data.len() as u64).wrapping_mul(8).to_le_bytes());

    for block in blocks.iter().chain(tail[..end].as_chunks::<64>().0) {
        let words: [u32; 16] = std::array::from_fn(|i| {
            let j = i * 4;
            u32::from_le_bytes([block[j], block[j + 1], block[j + 2], block[j + 3]])
        });
        let [mut a, mut b, mut c, mut d] = state;
        for (i, constant) in K.into_iter().enumerate() {
            let (function, term) = match i {
                0..=15 => ((b & c) | (!b & d), i),
                16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let next = a
                .wrapping_add(function)
                .wrapping_add(constant)
                .wrapping_add(words[term])
                .rotate_left(SHIFT[i / 16][i % 4]);
            (a, b, c, d) = (d, b.wrapping_add(next), b, c);
        }
        for (state, value) in state.iter_mut().zip([a, b, c, d]) {
            *state = state.wrapping_add(value);
        }
    }
    let mut digest = [0; 16];
    for (out, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *out = word.to_le_bytes();
    }
    Md5(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMAGE: &[u8; 2065] = &[b'a'; 2065];
    const IMAGE_MD5: &str = "10313ad2c99d333b4cc21562c16a3935";

    fn loopback(final_ack: &[u8], nonce: Option<&str>) -> (Result<(), OtaError>, Vec<usize>) {
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        udp.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let device = udp.local_addr().unwrap();
        thread::scope(|scope| {
            let mock = scope.spawn(move || {
                let mut buffer = [0; 128];
                let (len, peer) = udp.recv_from(&mut buffer).unwrap();
                let invitation = std::str::from_utf8(&buffer[..len]).unwrap();
                let mut fields = invitation.split_ascii_whitespace();
                assert_eq!(fields.next(), Some("0"));
                let port: u16 = fields.next().unwrap().parse().unwrap();
                assert_eq!(
                    invitation,
                    format!("0 {port} {} {IMAGE_MD5}\n", IMAGE.len())
                );
                if let Some(nonce) = nonce {
                    udp.send_to(format!("AUTH {nonce}").as_bytes(), peer)
                        .unwrap();
                    let (len, from) = udp.recv_from(&mut buffer).unwrap();
                    assert_eq!(from, peer);
                    let auth = std::str::from_utf8(&buffer[..len]).unwrap();
                    let mut fields = auth.split_ascii_whitespace();
                    assert_eq!(fields.next(), Some("200"));
                    let client = fields.next().unwrap();
                    assert_eq!(client.len(), 32);
                    assert!(client.bytes().all(|byte| byte.is_ascii_hexdigit()));
                    let challenge = format!("7fbb31cf616bb095f31cb1544af6587b:{nonce}:{client}");
                    let response = md5(challenge.as_bytes());
                    assert_eq!(auth, format!("200 {client} {response}\n"));
                }
                udp.send_to(b"OK", peer).unwrap();

                let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut received = [0; IMAGE.len()];
                // Three writes, including a last chunk whose acknowledgement isn't four bytes.
                let chunks = received.chunks_mut(1024);
                let last = chunks.len() - 1;
                for (index, chunk) in chunks.enumerate() {
                    stream.read_exact(chunk).unwrap();
                    let ack = if index == last {
                        [&b"17"[..], final_ack].concat()
                    } else {
                        b"1024".to_vec()
                    };
                    stream.write_all(&ack).unwrap();
                }
                assert_eq!(&received, IMAGE);
            });
            let mut progress = Vec::new();
            let result = upload_firmware(device, IMAGE, |bytes, size| {
                assert_eq!(size, IMAGE.len());
                progress.push(bytes);
            });
            mock.join().unwrap();
            (result, progress)
        })
    }

    #[test]
    fn upload_succeeds_with_final_ok_and_exact_invitation_and_image() {
        let (result, progress) = loopback(b"OK", None);
        result.unwrap();
        assert_eq!(progress, [0, 1024, 2048, IMAGE.len()]);
    }

    #[test]
    fn upload_fails_if_device_closes_without_final_ok() {
        const NONCE: &str = "0123456789abcdef0123456789abcdef";
        for reply in [&b""[..], b"O", b"NO"] {
            let (result, progress) = loopback(reply, Some(NONCE));
            assert!(
                matches!(result, Err(OtaError::MissingFinalAck)),
                "{result:?}"
            );
            assert_eq!(progress, [0, 1024, 2048]);
        }
    }

    #[test]
    fn md5_matches_rfc_vectors_including_two_padding_blocks() {
        for (message, expected) in [
            (&b""[..], "d41d8cd98f00b204e9800998ecf8427e"),
            (&b"abc"[..], "900150983cd24fb0d6963f7d28e17f72"),
            (
                &b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"[..],
                "d174ab98d277d9f5a5611c2c9f419d9f",
            ),
        ] {
            assert_eq!(md5(message).to_string(), expected);
        }
    }
}
