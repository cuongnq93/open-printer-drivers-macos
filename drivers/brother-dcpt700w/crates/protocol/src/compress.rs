//! 4-bit/pixel packing and row compression (docs/protocol.md §7, §8).
use crate::DecodeError;

/// Clears `out`, then packs drop levels (one byte per pixel, 0..=4) into 4 bits/pixel:
/// even pixels in the high nibble, odd pixels in the low nibble.
pub fn pack_row(levels: &[u8], out: &mut Vec<u8>) {
    out.clear();
    for pair in levels.chunks(2) {
        let lo = pair.get(1).copied().unwrap_or(0);
        out.push((pair[0] << 4) | lo);
    }
}

/// Clears `out`, then splits each byte into 2 elements (high nibble first).
pub fn unpack_row(packed: &[u8], out: &mut Vec<u8>) {
    out.clear();
    for &b in packed {
        out.push(b >> 4);
        out.push(b & 0x0F);
    }
}

/// Compresses one packed row, appending to `out`. Same algorithm as the original filter (§8).
pub fn compress_row(row: &[u8], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < row.len() {
        let mut zeros = 0usize;
        while i < row.len() && row[i] == 0 {
            zeros += 1;
            i += 1;
        }
        while zeros >= 31 {
            out.push(0x1F);
            zeros -= 31;
        }
        let start = i;
        while i < row.len() && row[i] != 0 && i - start < 7 {
            i += 1;
        }
        let literal = i - start;
        if literal > 0 || zeros > 0 {
            out.push(((literal as u8) << 5) | zeros as u8);
            out.extend_from_slice(&row[start..i]);
        }
    }
}

/// Decompresses the payload of a `G` command, appending to `out`. Offsets in errors are counted from the start of `payload`.
pub fn decompress(payload: &[u8], out: &mut Vec<u8>) -> Result<(), DecodeError> {
    let mut i = 0;
    while i < payload.len() {
        let c = payload[i];
        i += 1;
        let zeros = (c & 0x1F) as usize;
        let literal = (c >> 5) as usize;
        out.resize(out.len() + zeros, 0);
        if i + literal > payload.len() {
            return Err(DecodeError::Truncated { offset: i });
        }
        out.extend_from_slice(&payload[i..i + literal]);
        i += literal;
    }
    Ok(())
}
