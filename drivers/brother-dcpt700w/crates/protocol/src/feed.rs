use crate::consts::{FEED_MAX_UNITS, FEED_UNITS_PER_LINE};

/// Emits a paper-feed command of `lines` 600 dpi lines (docs/protocol.md §5): split greedily into `F` commands of <= 0x7FFF units.
pub fn write_feed(out: &mut Vec<u8>, lines: u32) {
    assert!(lines > 0, "paper feed of 0 lines");
    let mut units = lines * FEED_UNITS_PER_LINE;
    while units > FEED_MAX_UNITS {
        out.push(b'F');
        out.extend_from_slice(&(FEED_MAX_UNITS as u16).to_le_bytes());
        units -= FEED_MAX_UNITS;
    }
    out.push(b'F');
    out.extend_from_slice(&(units as u16).to_le_bytes());
}
