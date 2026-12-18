use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    RowLength { expected: usize, got: usize },
    Level { x: usize, level: u8 },
    TooManyRows { max: usize },
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncodeError::RowLength { expected, got } => {
                write!(f, "hàng dài {got} pixel, cần {expected}")
            }
            EncodeError::Level { x, level } => {
                write!(f, "mức giọt {level} tại x={x} vượt quá 4")
            }
            EncodeError::TooManyRows { max } => write!(f, "trang chỉ có {max} hàng in"),
        }
    }
}

impl std::error::Error for EncodeError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Truncated {
        offset: usize,
    },
    Unexpected {
        offset: usize,
        byte: u8,
        expected: &'static str,
    },
    UnknownHeader {
        offset: usize,
    },
    RowLength {
        offset: usize,
        expected: usize,
        got: usize,
    },
    BadPosition {
        offset: usize,
        detail: String,
    },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Truncated { offset } => write!(f, "dữ liệu bị cụt tại {offset:#x}"),
            DecodeError::Unexpected {
                offset,
                byte,
                expected,
            } => {
                write!(f, "byte {byte:#04x} tại {offset:#x}, mong đợi {expected}")
            }
            DecodeError::UnknownHeader { offset } => {
                write!(f, "header trang không nhận ra tại {offset:#x}")
            }
            DecodeError::RowLength {
                offset,
                expected,
                got,
            } => {
                write!(
                    f,
                    "hàng tại {offset:#x} giải nén ra {got} byte, cần {expected}"
                )
            }
            DecodeError::BadPosition { offset, detail } => {
                write!(f, "vị trí sai tại {offset:#x}: {detail}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}
