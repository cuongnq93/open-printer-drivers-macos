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
            RasterError::Io(e) => write!(f, "lỗi đọc: {e}"),
            RasterError::BadSync(s) => write!(f, "sync word không hợp lệ: {s:02x?}"),
            RasterError::Truncated => write!(f, "luồng raster bị cụt"),
            RasterError::Unsupported(m) => write!(f, "không hỗ trợ: {m}"),
            RasterError::Corrupt(m) => write!(f, "dữ liệu raster hỏng: {m}"),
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
