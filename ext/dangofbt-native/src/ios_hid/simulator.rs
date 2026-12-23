//! A single stationary SlimeNRF tracker, only on an explicit simulator launch.

use dangofbt_protocol::hid::HID_REPORT_SIZE;

use super::{Duration, Method, UserClient, io, thread};

#[derive(Default)]
pub(super) enum Receiver {
    #[default]
    WaitingForHello,
    Dongle,
    WaitingForList,
    Registration,
    Streaming(u8),
}

impl UserClient for Receiver {
    fn call(&mut self, method: Method, input: &[u8], output: &mut [u8]) -> io::Result<usize> {
        let rotation;
        let response: &[u8] = match method {
            Method::Describe => b"\x01\x09\x12\x90\x76SIM-HID",
            Method::Write => {
                if input.len() != HID_REPORT_SIZE {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "invalid HID command length",
                    ));
                }
                let is_hello = input[1] == 204 && input[2] == 3 && input[3] == 1;
                let is_list = input[1] == 207;
                let is_keepalive_or_tracker = is_hello || is_list || input[1] == 50;
                *self = match *self {
                    Self::WaitingForHello if is_hello => Self::Dongle,
                    Self::Dongle if is_hello => Self::Dongle,
                    Self::WaitingForList if is_list => Self::Registration,
                    Self::WaitingForList if is_hello => Self::WaitingForList,
                    Self::Registration if is_keepalive_or_tracker => Self::Registration,
                    Self::Streaming(seq) if is_keepalive_or_tracker => Self::Streaming(seq),
                    _ => {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "unexpected HID command",
                        ));
                    }
                };
                return Ok(0);
            }
            Method::Read => {
                let timeout = u32::from_le_bytes(input.try_into().map_err(io::Error::other)?);
                match self {
                    Self::Dongle => {
                        *self = Self::WaitingForList;
                        // v3 receiver info and model.
                        b"\0\xcd\x01\x0c\x01\x02\x03\x04\x05\x06\x07\x08\0\0\x04\x05\0\xcd\x02\x07SIM-HID"
                    }
                    Self::Registration => {
                        *self = Self::Streaming(2);
                        &[1, 208, 3, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2]
                    }
                    Self::Streaming(seq) => {
                        thread::sleep(Duration::from_millis(u64::from(timeout.min(20))));
                        if timeout < 20 {
                            return Ok(0);
                        }
                        // Q15 identity quaternion for slot 3.
                        rotation = [*seq, 9, 3, 0, 0, 0, 0, 0, 0, 255, 127];
                        *seq = seq.wrapping_add(1);
                        &rotation
                    }
                    _ => {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "missing HID command",
                        ));
                    }
                }
            }
        };
        output
            .get_mut(..response.len())
            .ok_or(io::ErrorKind::InvalidInput)?
            .copy_from_slice(response);
        Ok(response.len())
    }
}
