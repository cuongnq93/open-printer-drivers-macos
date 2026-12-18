//! Encodes a page into a command stream (docs/protocol.md §1, §5, §6, §9, §11).
use crate::compress::{compress_row, pack_row};
use crate::consts::{JOB_END, JOB_START, MAX_LEVEL, PAD_LEN, PAGE_END, PAGE_START, PASS_INIT};
use crate::feed::write_feed;
use crate::paper::{page_header, Mode, Paper};
use crate::EncodeError;
use std::io::{self, Write};

/// A halftoned page, kept as compressed rows (spec §12.4).
pub struct PageBuffer {
    paper: Paper,
    mode: Mode,
    /// `planes[q][j]`: compressed payload of print row `j`, plane `q` (C, M, Y, K); `None` = empty row.
    planes: [Vec<Option<Vec<u8>>>; 4],
    /// Level 0..=4 histogram of the K plane for each row (the `g` counter in Mono).
    k_hist: Vec<[u32; 5]>,
    pushed: usize,
    packed: Vec<u8>,
}

impl PageBuffer {
    pub fn new(paper: Paper, mode: Mode) -> Self {
        let rows = paper.rows();
        Self {
            paper,
            mode,
            planes: std::array::from_fn(|_| vec![None; rows]),
            k_hist: vec![[0; 5]; rows],
            pushed: 0,
            packed: Vec::with_capacity(paper.width() / 2),
        }
    }

    pub fn paper(&self) -> Paper {
        self.paper
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn rows_pushed(&self) -> usize {
        self.pushed
    }

    /// Adds the next print row. `planes` is in the order C, M, Y, K; each plane has `W` elements 0..=4.
    /// In Mono only K is used; C, M, Y are ignored.
    pub fn push_row(&mut self, planes: [&[u8]; 4]) -> Result<(), EncodeError> {
        let max = self.paper.rows();
        if self.pushed >= max {
            return Err(EncodeError::TooManyRows { max });
        }
        let width = self.paper.width();
        let used: &[usize] = match self.mode {
            Mode::Color => &[0, 1, 2, 3],
            Mode::Mono => &[3],
        };
        for &q in used {
            let levels = planes[q];
            if levels.len() != width {
                return Err(EncodeError::RowLength {
                    expected: width,
                    got: levels.len(),
                });
            }
            if let Some(x) = levels.iter().position(|&l| l > MAX_LEVEL) {
                return Err(EncodeError::Level {
                    x,
                    level: levels[x],
                });
            }
        }
        let j = self.pushed;
        for &q in used {
            let levels = planes[q];
            if q == 3 {
                let mut hist = [0u32; 5];
                for &l in levels {
                    hist[l as usize] += 1;
                }
                self.k_hist[j] = hist;
            }
            if levels.iter().all(|&l| l == 0) {
                continue;
            }
            pack_row(levels, &mut self.packed);
            let mut payload = Vec::new();
            compress_row(&self.packed, &mut payload);
            self.planes[q][j] = Some(payload);
        }
        self.pushed += 1;
        Ok(())
    }
}

/// Writes a job: padding and `JOB_START` before the first page, `JOB_END` at the end.
pub struct JobWriter<W: Write> {
    out: W,
    started: bool,
}

impl<W: Write> JobWriter<W> {
    pub fn new(out: W) -> Self {
        Self {
            out,
            started: false,
        }
    }

    pub fn has_started(&self) -> bool {
        self.started
    }

    pub fn write_page(&mut self, page: &PageBuffer) -> io::Result<()> {
        let mut buf = Vec::new();
        if !self.started {
            buf.resize(PAD_LEN, 0);
            buf.extend_from_slice(&JOB_START);
            self.started = true;
        }
        encode_page(page, &mut buf);
        self.out.write_all(&buf)
    }

    /// Emits `JOB_END` if any page was written, flushes and returns the writer.
    pub fn finish(mut self) -> io::Result<W> {
        if self.started {
            self.out.write_all(&JOB_END)?;
        }
        self.out.flush()?;
        Ok(self.out)
    }
}

fn encode_page(p: &PageBuffer, out: &mut Vec<u8>) {
    out.extend_from_slice(&PAGE_START);
    out.extend_from_slice(page_header(p.paper, p.mode));
    match p.mode {
        Mode::Color => encode_color_body(p, out),
        Mode::Mono => encode_mono_body(p, out),
    }
    out.push(PAGE_END);
}

fn write_gcount(out: &mut Vec<u8>, id: u8, level: u8, count: u32) {
    out.extend_from_slice(&[b'g', id, level]);
    out.extend_from_slice(&count.to_le_bytes());
}

fn write_entry(out: &mut Vec<u8>, payload: Option<&[u8]>) {
    match payload {
        None => out.push(b'Z'),
        Some(p) => {
            out.push(b'G');
            out.extend_from_slice(&(p.len() as u16).to_le_bytes());
            out.extend_from_slice(p);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    A,
    B,
    C,
}

/// Row `r` belongs to the part the slot is responsible for (§6.5, §9.3).
fn owns(slot: Slot, r: i64) -> bool {
    match slot {
        Slot::A => (6..=209).contains(&r),
        Slot::B => r % 3 == 0 && (3..=204).contains(&r),
        Slot::C => r % 3 == 0 && (0..=201).contains(&r),
    }
}

/// Cell (r, q) may be printed in this slot (§9.3).
fn allowed(slot: Slot, q: usize, r: i64) -> bool {
    if q == 3 {
        return slot == Slot::A && (6..=209).contains(&r);
    }
    r % 3 == 0
        && match slot {
            Slot::A => (6..=207).contains(&r),
            Slot::B => (3..=204).contains(&r),
            Slot::C => (0..=201).contains(&r),
        }
}

fn color_cell(p: &PageBuffer, slot: Slot, f: i64, last: i64, r: i64, q: usize) -> Option<&[u8]> {
    if !allowed(slot, q, r) {
        return None;
    }
    let y = f - 420 + 2 * r;
    if y < 0 || y > last {
        return None;
    }
    p.planes[q][(y / 2) as usize].as_deref()
}

/// Fixed pass schedule of Color mode (§9.3); the `D` flag is always 00 (spec §12.4).
fn encode_color_body(p: &PageBuffer, out: &mut Vec<u8>) {
    let w = p.paper.width() as u32;
    let last = p.paper.height_lines() as i64 - 2;
    let triples = (last - 402 + 407) / 408 + 1;
    write_feed(out, 12);
    for t in 0..triples {
        let fa = 404 + 408 * t;
        for (slot, off, pre) in [(Slot::A, 0, 392), (Slot::B, 8, 8), (Slot::C, 16, 8)] {
            write_feed(out, pre);
            let f = fa + off;
            let has_data =
                (0..210).any(|r| (0..4).any(|q| color_cell(p, slot, f, last, r, q).is_some()));
            if !has_data {
                continue;
            }
            let last_own = (0..210i64)
                .rev()
                .find(|&r| owns(slot, r) && f - 420 + 2 * r <= last)
                .expect("a pass with data implies the slot has a row in the page");
            let zero_count = w * (209 - last_own) as u32;
            out.extend_from_slice(&[b'D', 0x00]);
            out.extend_from_slice(&PASS_INIT);
            for id in [2u8, 3, 1, 0] {
                for level in 0..=4u8 {
                    write_gcount(out, id, level, if level == 0 { zero_count } else { 0 });
                }
            }
            for r in 0..210 {
                for q in 0..4 {
                    write_entry(out, color_cell(p, slot, f, last, r, q));
                }
            }
        }
    }
}

/// Pass schedule of Mono mode, content-dependent (§9.4, §11).
fn encode_mono_body(p: &PageBuffer, out: &mut Vec<u8>) {
    let w = p.paper.width() as u32;
    let h = p.paper.height_lines() as i64;
    let last = h - 2;
    let blank_hist = [w, 0, 0, 0, 0];
    let row_at = |y: i64| -> Option<usize> { (y <= last).then_some((y / 2) as usize) };
    let mut pos: i64 = 0;
    let mut next_free: i64 = 0;
    let mut last_y0: Option<i64> = None;
    for j in 0..p.paper.rows() {
        if p.planes[3][j].is_none() {
            continue;
        }
        let y0 = 2 * j as i64;
        if y0 < next_free {
            continue;
        }
        let f = y0 + 418;
        write_feed(out, (f - pos) as u32);
        pos = f;
        out.extend_from_slice(&PASS_INIT);
        let mut hist = [0u32; 5];
        for r in 0..209i64 {
            let row_hist = match row_at(y0 + 2 * r) {
                Some(jj) if p.planes[3][jj].is_some() => p.k_hist[jj],
                _ => blank_hist,
            };
            for (a, b) in hist.iter_mut().zip(row_hist) {
                *a += b;
            }
        }
        for (level, count) in hist.iter().enumerate() {
            write_gcount(out, 0, level as u8, *count);
        }
        for r in 0..209i64 {
            let payload = row_at(y0 + 2 * r).and_then(|jj| p.planes[3][jj].as_deref());
            write_entry(out, payload);
        }
        next_free = y0 + 418;
        last_y0 = Some(y0);
    }
    if last_y0.is_none_or(|y0| y0 + 418 < h) {
        write_feed(out, (h + 418 - pos) as u32);
    }
}
