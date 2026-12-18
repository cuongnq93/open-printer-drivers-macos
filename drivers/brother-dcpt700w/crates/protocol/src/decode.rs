//! Giải mã luồng lệnh thành ảnh plane (docs/protocol.md §1, §6, §9). Dùng cho brdump và test.
use crate::compress::decompress;
use crate::consts::{JOB_END, JOB_START, PAD_LEN, PAGE_END, PAGE_START, PASS_INIT};
use crate::paper::{identify_header, Mode, Paper};
use crate::DecodeError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassInfo {
    /// Vị trí giấy khi phát pass, dòng 600 dpi (`f`).
    pub f: u32,
    /// Giá trị cờ `D` (chỉ ở Color).
    pub d: Option<u8>,
    /// Số lệnh `G` trong pass.
    pub data_rows: usize,
}

#[derive(Debug, Clone)]
pub struct DecodedPage {
    pub paper: Paper,
    pub mode: Mode,
    /// `planes[q][j]`: hàng in `j` (y = 2j) của plane `q` (C, M, Y, K), đã giải nén (W/2 byte).
    pub planes: [Vec<Option<Vec<u8>>>; 4],
    /// Giá trị các lệnh `F` theo thứ tự (đơn vị 1/40 dòng).
    pub feeds: Vec<u32>,
    pub passes: Vec<PassInfo>,
    /// Offset tuyệt đối của byte giá trị sau mỗi lệnh `D`.
    pub d_offsets: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct DecodedJob {
    pub pages: Vec<DecodedPage>,
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn u8(&mut self) -> Result<u8, DecodeError> {
        let b = *self
            .data
            .get(self.pos)
            .ok_or(DecodeError::Truncated { offset: self.pos })?;
        self.pos += 1;
        Ok(b)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if self.pos + n > self.data.len() {
            return Err(DecodeError::Truncated { offset: self.pos });
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u16le(&mut self) -> Result<u16, DecodeError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn expect(&mut self, bytes: &[u8], what: &'static str) -> Result<(), DecodeError> {
        let start = self.pos;
        let got = self.take(bytes.len())?;
        if let Some(i) = got.iter().zip(bytes).position(|(a, b)| a != b) {
            return Err(DecodeError::Unexpected {
                offset: start + i,
                byte: got[i],
                expected: what,
            });
        }
        Ok(())
    }
}

pub fn decode(data: &[u8]) -> Result<DecodedJob, DecodeError> {
    let mut c = Cursor { data, pos: 0 };
    let pad = c.take(PAD_LEN)?;
    if let Some(i) = pad.iter().position(|&b| b != 0) {
        return Err(DecodeError::Unexpected {
            offset: i,
            byte: pad[i],
            expected: "phần đệm 00",
        });
    }
    c.expect(&JOB_START, "JOB_START")?;
    let mut pages = Vec::new();
    while c.data[c.pos..] != JOB_END[..] {
        c.expect(&PAGE_START, "PAGE_START")?;
        pages.push(decode_page(&mut c)?);
    }
    Ok(DecodedJob { pages })
}

fn decode_page(c: &mut Cursor<'_>) -> Result<DecodedPage, DecodeError> {
    let hdr_offset = c.pos;
    let (paper, mode) =
        identify_header(c.take(50)?).ok_or(DecodeError::UnknownHeader { offset: hdr_offset })?;
    let rows = paper.rows();
    let mut page = DecodedPage {
        paper,
        mode,
        planes: std::array::from_fn(|_| vec![None; rows]),
        feeds: Vec::new(),
        passes: Vec::new(),
        d_offsets: Vec::new(),
    };
    let mut pos_units: u64 = 0;
    loop {
        let offset = c.pos;
        match c.u8()? {
            b'F' => {
                let v = c.u16le()? as u32;
                if v == 0 {
                    return Err(DecodeError::BadPosition {
                        offset,
                        detail: "F 0".into(),
                    });
                }
                page.feeds.push(v);
                pos_units += v as u64;
            }
            PAGE_END => return Ok(page),
            b'D' if mode == Mode::Color => {
                page.d_offsets.push(c.pos);
                let d = c.u8()?;
                c.expect(&PASS_INIT, "i 76 54 32 01")?;
                decode_pass(c, &mut page, pos_units, Some(d), offset)?;
            }
            b'i' if mode == Mode::Mono => {
                c.pos = offset;
                c.expect(&PASS_INIT, "i 76 54 32 01")?;
                decode_pass(c, &mut page, pos_units, None, offset)?;
            }
            byte => {
                return Err(DecodeError::Unexpected {
                    offset,
                    byte,
                    expected: "F, D/i hoặc 0C",
                })
            }
        }
    }
}

fn decode_pass(
    c: &mut Cursor<'_>,
    page: &mut DecodedPage,
    pos_units: u64,
    d: Option<u8>,
    pass_offset: usize,
) -> Result<(), DecodeError> {
    if !pos_units.is_multiple_of(40) {
        return Err(DecodeError::BadPosition {
            offset: pass_offset,
            detail: "vị trí giấy không phải số dòng nguyên".into(),
        });
    }
    let f = (pos_units / 40) as i64;
    let (gcounts, entries, base) = match page.mode {
        Mode::Color => (20, 840, 420),
        Mode::Mono => (5, 209, 418),
    };
    for _ in 0..gcounts {
        c.expect(b"g", "g")?;
        c.take(6)?;
    }
    let half = page.paper.width() / 2;
    let last = page.paper.height_lines() as i64 - 2;
    let mut data_rows = 0;
    for k in 0..entries {
        let (r, q) = match page.mode {
            Mode::Color => (k / 4, k % 4),
            Mode::Mono => (k, 3),
        };
        let offset = c.pos;
        match c.u8()? {
            b'Z' => {}
            b'G' => {
                let len = c.u16le()? as usize;
                let payload = c.take(len)?;
                let mut row = Vec::with_capacity(half);
                decompress(payload, &mut row).map_err(|_| DecodeError::Truncated { offset })?;
                if row.len() != half {
                    return Err(DecodeError::RowLength {
                        offset,
                        expected: half,
                        got: row.len(),
                    });
                }
                let y = f - base + 2 * r as i64;
                if y < 0 || y > last || y % 2 != 0 {
                    return Err(DecodeError::BadPosition {
                        offset,
                        detail: format!("hàng in y={y} nằm ngoài trang"),
                    });
                }
                let slot = &mut page.planes[q][(y / 2) as usize];
                if slot.is_some() {
                    return Err(DecodeError::BadPosition {
                        offset,
                        detail: format!("hàng y={y} plane {q} được in hai lần"),
                    });
                }
                *slot = Some(row);
                data_rows += 1;
            }
            byte => {
                return Err(DecodeError::Unexpected {
                    offset,
                    byte,
                    expected: "Z hoặc G",
                })
            }
        }
    }
    page.passes.push(PassInfo {
        f: f as u32,
        d,
        data_rows,
    });
    Ok(())
}
