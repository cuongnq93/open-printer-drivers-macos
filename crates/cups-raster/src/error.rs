use std::{fmt, io};

#[derive(Debug)]
pub enum RasterError {
    Io(io::Error),
    BadSync([u8; 4]),
    Truncated,
    Unsupported(String),
    Corrupt(String),
}

impl fmt::Display for RasterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RasterError::Io(e) => write!(f, "read error: {e}"),
            RasterError::BadSync(s) => write!(f, "invalid sync word: {s:02x?}"),
            RasterError::Truncated => write!(f, "raster stream is truncated"),
            RasterError::Unsupported(m) => write!(f, "unsupported: {m}"),
            RasterError::Corrupt(m) => write!(f, "corrupt raster data: {m}"),
        }
    }
}

impl std::error::Error for RasterError {}

impl From<io::Error> for RasterError {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            RasterError::Truncated
        } else {
            RasterError::Io(e)
        }
    }
}
