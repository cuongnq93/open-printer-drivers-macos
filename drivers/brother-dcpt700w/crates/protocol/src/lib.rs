//! Encodes and decodes Brother DCP-T700W command streams.
//! Protocol notes: drivers/brother-dcpt700w/docs/protocol.md (the `docs/protocol.md §N` citations below refer to it).
#![forbid(unsafe_code)]

mod compress;
pub mod consts;
mod decode;
mod encode;
mod error;
mod feed;
mod paper;

pub use compress::{compress_row, decompress, pack_row, unpack_row};
pub use decode::{decode, DecodedJob, DecodedPage, PassInfo};
pub use encode::{JobWriter, PageBuffer};
pub use error::{DecodeError, EncodeError};
pub use feed::write_feed;
pub use paper::{page_header, Mode, Paper};
