use std::io::{self, Read, Write};

use pinax_web::sessions::Size;

pub const REQUESTS: u32 = 0;

const LARGEST: usize = 16 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Data = 0,
    Credit = 1,
    Close = 2,
    Resize = 3,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub channel: u32,
    pub kind: Option<Kind>,
    pub payload: Vec<u8>,
}

pub fn write(to: &mut impl Write, channel: u32, kind: Kind, payload: &[u8]) -> io::Result<()> {
    for part in payload.chunks(LARGEST).chain(payload.is_empty().then_some(payload)) {
        let mut frame = Vec::with_capacity(9 + part.len());
        frame.extend(channel.to_le_bytes());
        frame.push(kind as u8);
        frame.extend((part.len() as u32).to_le_bytes());
        frame.extend(part);
        to.write_all(&frame)?;
    }
    to.flush()
}

pub fn read(from: &mut impl Read) -> io::Result<Frame> {
    let (mut channel, mut kind, mut length) = ([0; 4], [0; 1], [0; 4]);
    from.read_exact(&mut channel)?;
    from.read_exact(&mut kind)?;
    from.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length) as usize;
    if length > LARGEST {
        return Err(io::Error::other(format!("a frame of {length} bytes")));
    }
    let mut payload = vec![0; length];
    from.read_exact(&mut payload)?;
    let kind = [Kind::Data, Kind::Credit, Kind::Close, Kind::Resize].into_iter().find(|known| *known as u8 == kind[0]);
    Ok(Frame { channel: u32::from_le_bytes(channel), kind, payload })
}

pub fn sized(size: Size) -> Vec<u8> {
    [size.cols.to_le_bytes(), size.rows.to_le_bytes()].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_its_channel_its_kind_its_length_and_its_bytes() {
        let mut wire = Vec::new();
        write(&mut wire, 7, Kind::Resize, &sized(Size { cols: 80, rows: 300 })).expect("written");
        assert_eq!(wire, [7, 0, 0, 0, 3, 4, 0, 0, 0, 80, 0, 44, 1]);
        write(&mut wire, 1, Kind::Close, b"").expect("written");
        let mut from = wire.as_slice();
        let first = read(&mut from).expect("a frame");
        assert_eq!(first, Frame { channel: 7, kind: Some(Kind::Resize), payload: vec![80, 0, 44, 1] });
        assert_eq!(read(&mut from).expect("a frame"), Frame { channel: 1, kind: Some(Kind::Close), payload: vec![] });
        assert!(read(&mut from).is_err(), "the end");
    }

    #[test]
    fn what_is_past_a_frame_goes_in_the_next_and_what_is_unknown_has_no_kind() {
        let mut wire = Vec::new();
        write(&mut wire, 1, Kind::Data, &vec![b'x'; LARGEST + 1]).expect("written");
        let mut from = wire.as_slice();
        assert_eq!(read(&mut from).expect("a frame").payload.len(), LARGEST);
        assert_eq!(read(&mut from).expect("a frame").payload, b"x");
        assert_eq!(read(&mut [1, 0, 0, 0, 9, 0, 0, 0, 0].as_slice()).expect("a frame").kind, None);
        assert!(read(&mut [1, 0, 0, 0, 0, 255, 255, 255, 255].as_slice()).is_err(), "past the largest");
    }
}
