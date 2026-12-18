use crate::consts::{FEED_MAX_UNITS, FEED_UNITS_PER_LINE};

/// Phát lệnh kéo giấy `lines` dòng 600 dpi (docs/protocol.md §5): tách tham lam thành các `F` ≤ 0x7FFF đơn vị.
pub fn write_feed(out: &mut Vec<u8>, lines: u32) {
    assert!(lines > 0, "kéo giấy 0 dòng");
    let mut units = lines * FEED_UNITS_PER_LINE;
    while units > FEED_MAX_UNITS {
        out.push(b'F');
        out.extend_from_slice(&(FEED_MAX_UNITS as u16).to_le_bytes());
        units -= FEED_MAX_UNITS;
    }
    out.push(b'F');
    out.extend_from_slice(&(units as u16).to_le_bytes());
}
