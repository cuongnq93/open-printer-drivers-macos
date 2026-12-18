//! Đọc luồng CUPS Raster (v2 nén, v3), không dùng libcups. v1 không được hỗ trợ.
#![forbid(unsafe_code)]

mod error;
mod header;
mod reader;

pub use error::RasterError;
pub use header::{
    Endian, PageHeader, CSPACE_RGB, CSPACE_SRGB, CSPACE_SW, CSPACE_W, HEADER_LEN,
};
pub use reader::{RasterReader, Version};
