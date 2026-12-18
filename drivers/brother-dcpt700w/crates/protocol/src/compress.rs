//! Đóng gói 4 bit/pixel và nén hàng (docs/protocol.md §7, §8).
use crate::DecodeError;

/// Xoá `out` rồi đóng gói mức giọt (mỗi pixel một byte, 0..=4) thành 4 bit/pixel:
/// pixel chẵn ở nibble cao, pixel lẻ ở nibble thấp.
pub fn pack_row(levels: &[u8], out: &mut Vec<u8>) {
    out.clear();
    for pair in levels.chunks(2) {
        let lo = pair.get(1).copied().unwrap_or(0);
        out.push((pair[0] << 4) | lo);
    }
}

/// Xoá `out` rồi tách mỗi byte thành 2 phần tử (nibble cao trước).
pub fn unpack_row(packed: &[u8], out: &mut Vec<u8>) {
    out.clear();
    for &b in packed {
        out.push(b >> 4);
        out.push(b & 0x0F);
    }
}

/// Nén một hàng đã đóng gói, nối vào `out`. Đúng thuật toán của filter gốc (§8).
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

/// Giải nén payload của lệnh `G`, nối vào `out`. Offset trong lỗi tính từ đầu `payload`.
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
