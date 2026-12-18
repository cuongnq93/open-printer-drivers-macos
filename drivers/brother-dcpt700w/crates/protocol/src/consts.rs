//! Hằng số của giao thức (docs/protocol.md §1, §2, §5, §6).

/// Phần đệm `00` đầu job.
pub const PAD_LEN: usize = 4608;
pub const JOB_START: [u8; 7] = [0x1B, 0x7C, 0x01, 0x00, 0x0E, 0x1B, 0x40];
pub const PAGE_START: [u8; 5] = [0x1B, 0x7C, 0x01, 0x00, 0x0E];
pub const PAGE_END: u8 = 0x0C;
pub const JOB_END: [u8; 2] = [0x1B, 0x40];
pub const PASS_INIT: [u8; 5] = [b'i', 0x76, 0x54, 0x32, 0x01];
/// Mức giọt lớn nhất.
pub const MAX_LEVEL: u8 = 4;
/// Đơn vị của lệnh `F`: 1/40 dòng 600 dpi.
pub const FEED_UNITS_PER_LINE: u32 = 40;
pub const FEED_MAX_UNITS: u32 = 0x7FFF;
