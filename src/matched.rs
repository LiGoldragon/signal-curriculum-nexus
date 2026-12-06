//! The distinct CST1 route: a server offer and identical client echo, then
//! one bounded archive each way. The offer identifies a contract, not a peer.

pub const OFFER: [u8; 40] = *include_bytes!("../ethos/cst1.offer");
pub const CONTRACT_SOURCE: &[u8] = include_bytes!("../ethos/signal.ethos");
pub const FRAME_LIMIT: usize = 64 * 1024 * 1024;

/// A nonempty length on the matched wire, in big-endian bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameLength(u32);

impl TryFrom<usize> for FrameLength {
    type Error = ();

    fn try_from(length: usize) -> Result<Self, Self::Error> {
        if (1..=FRAME_LIMIT).contains(&length) {
            Ok(Self(length as u32))
        } else {
            Err(())
        }
    }
}

impl TryFrom<[u8; 4]> for FrameLength {
    type Error = ();

    fn try_from(bytes: [u8; 4]) -> Result<Self, Self::Error> {
        Self::try_from(u32::from_be_bytes(bytes) as usize)
    }
}

impl From<FrameLength> for usize {
    fn from(length: FrameLength) -> Self {
        length.0 as usize
    }
}

impl From<FrameLength> for [u8; 4] {
    fn from(length: FrameLength) -> Self {
        length.0.to_be_bytes()
    }
}
