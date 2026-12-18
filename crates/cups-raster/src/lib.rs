//! Reads CUPS Raster streams (v2 compressed, v3) without libcups. v1 is not supported.
#![forbid(unsafe_code)]

mod error;
mod header;
mod reader;

pub use error::RasterError;
pub use header::{Endian, PageHeader, CSPACE_RGB, CSPACE_SRGB, CSPACE_SW, CSPACE_W, HEADER_LEN};
pub use reader::{RasterReader, Version};
