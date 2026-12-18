//! Mã hoá và giải mã luồng lệnh của Brother DCP-T700W (xem docs/protocol.md).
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
