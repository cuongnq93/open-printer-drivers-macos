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
                write!(f, "row is {got} pixels long, need {expected}")
            }
            EncodeError::Level { x, level } => {
                write!(f, "drop level {level} at x={x} exceeds 4")
            }
            EncodeError::TooManyRows { max } => write!(f, "page has only {max} print rows"),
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
            DecodeError::Truncated { offset } => write!(f, "data truncated at {offset:#x}"),
            DecodeError::Unexpected {
                offset,
                byte,
                expected,
            } => {
                write!(f, "byte {byte:#04x} at {offset:#x}, expected {expected}")
            }
            DecodeError::UnknownHeader { offset } => {
                write!(f, "unrecognised page header at {offset:#x}")
            }
            DecodeError::RowLength {
                offset,
                expected,
                got,
            } => {
                write!(
                    f,
                    "row at {offset:#x} decompressed to {got} bytes, need {expected}"
                )
            }
            DecodeError::BadPosition { offset, detail } => {
                write!(f, "bad position at {offset:#x}: {detail}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}
