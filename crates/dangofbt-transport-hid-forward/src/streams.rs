//! Bounded incremental framing. A partial write keeps precisely its unsent
//! suffix. Neither a reset nor a FIN is treated as another frame boundary.
use bytes::{Buf, BytesMut};
use dangofbt_protocol::hid_forward::{Frame, MAX_FRAME};
use quinn_proto::{Connection, ReadError, StreamId, WriteError};
use std::io;

#[derive(Default)]
pub(crate) struct Stream {
    input: BytesMut,
    output: BytesMut,
    pub finishing: bool,
    pub sent_fin: bool,
    pub received_fin: bool,
    pub detached: bool,
}

pub(crate) fn protocol() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid HID forwarding stream")
}

impl Stream {
    pub(crate) fn queue(&mut self, frame: Frame) -> io::Result<()> {
        if self.finishing || self.output.len() > 64 * 1024 {
            return Err(protocol());
        }
        self.output
            .extend_from_slice(&frame.encode().map_err(io::Error::other)?);
        if matches!(frame, Frame::Detach(_)) {
            self.finishing = true;
        }
        Ok(())
    }

    pub(crate) fn pending(&self) -> bool {
        !self.output.is_empty()
    }

    pub(crate) fn write(&mut self, conn: &mut Connection, id: StreamId) -> io::Result<()> {
        while !self.output.is_empty() {
            match conn.send_stream(id).write(&self.output) {
                Ok(0) | Err(WriteError::Blocked) => return Ok(()),
                Ok(n) => self.output.advance(n),
                Err(_) => return Err(protocol()),
            }
        }
        if self.finishing && !self.sent_fin {
            conn.send_stream(id).finish().map_err(|_| protocol())?;
            self.sent_fin = true;
        }
        Ok(())
    }

    /// A reset drops the entire device generation, even if a prefix is buffered.
    pub(crate) fn read(
        &mut self,
        conn: &mut Connection,
        id: StreamId,
    ) -> io::Result<Option<Vec<Frame>>> {
        if self.received_fin {
            return Ok(Some(Vec::new()));
        }
        let mut stream = conn.recv_stream(id);
        let mut chunks = stream.read(true).map_err(|_| protocol())?;
        let mut frames = Vec::new();
        loop {
            match chunks.next(4096) {
                Ok(Some(chunk)) => {
                    self.input.extend_from_slice(&chunk.bytes);
                    while let Some((frame, used)) =
                        Frame::decode(&self.input).map_err(io::Error::other)?
                    {
                        if self.detached || frames.len() >= 1024 {
                            return Err(protocol());
                        }
                        self.detached = matches!(frame, Frame::Detach(_));
                        frames.push(frame);
                        self.input.advance(used);
                    }
                    if self.input.len() > MAX_FRAME + 2 {
                        return Err(protocol());
                    }
                }
                Ok(None) => {
                    if !self.input.is_empty() {
                        return Err(protocol());
                    }
                    self.received_fin = true;
                    break;
                }
                Err(ReadError::Blocked) => break,
                Err(ReadError::Reset(_)) => {
                    let _ = chunks.finalize();
                    return Ok(None);
                }
            }
        }
        let _ = chunks.finalize();
        Ok(Some(frames))
    }
}
