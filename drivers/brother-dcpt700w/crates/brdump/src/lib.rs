//! Debug tool: summarises, dumps plane images and re-encodes DCP-T700W command streams.
//! Protocol notes: drivers/brother-dcpt700w/docs/protocol.md.
#![forbid(unsafe_code)]

use dcpt700w_protocol::{unpack_row, DecodedJob, DecodedPage, JobWriter, PageBuffer};
use std::fmt::Write as _;
use std::io::{self, Write};

pub const PLANE_NAMES: [&str; 4] = ["C", "M", "Y", "K"];

pub fn summarize(job: &DecodedJob) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "pages: {}", job.pages.len());
    for (i, p) in job.pages.iter().enumerate() {
        let lines: u64 = p.feeds.iter().map(|&u| u as u64).sum::<u64>() / 40;
        let _ = writeln!(
            s,
            "page {}: {:?} {:?}, paper feed {lines} lines, {} pass",
            i + 1,
            p.paper,
            p.mode,
            p.passes.len()
        );
        for (name, rows) in PLANE_NAMES.iter().zip(&p.planes) {
            let n = rows.iter().filter(|r| r.is_some()).count();
            if n > 0 {
                let _ = writeln!(s, "  plane {name}: {n} rows with ink");
            }
        }
        for pass in &p.passes {
            let d = pass
                .d
                .map_or_else(|| "-".to_string(), |d| format!("{d:02X}"));
            let _ = writeln!(s, "  pass f={} D={d} G={}", pass.f, pass.data_rows);
        }
    }
    s
}

/// PGM (P5) image of one plane: each print row is one image line; 255 = no ink, darker with the drop level.
pub fn write_pgm<W: Write>(out: &mut W, page: &DecodedPage, plane: usize) -> io::Result<()> {
    let w = page.paper.width();
    write!(out, "P5\n{w} {}\n255\n", page.paper.rows())?;
    let blank = vec![255u8; w];
    let mut levels = Vec::new();
    let mut pixels = vec![0u8; w];
    for row in &page.planes[plane] {
        match row {
            None => out.write_all(&blank)?,
            Some(packed) => {
                unpack_row(packed, &mut levels);
                for (px, &l) in pixels.iter_mut().zip(&levels) {
                    *px = 255u8.saturating_sub(l.saturating_mul(63));
                }
                out.write_all(&pixels)?;
            }
        }
    }
    Ok(())
}

/// Re-encodes a decoded job with the project's encoder (the `D` flag becomes 00).
pub fn reencode(job: &DecodedJob) -> io::Result<Vec<u8>> {
    let mut writer = JobWriter::new(Vec::new());
    let mut levels = Vec::new();
    for page in &job.pages {
        let w = page.paper.width();
        let mut buf = PageBuffer::new(page.paper, page.mode);
        let mut planes: [Vec<u8>; 4] = std::array::from_fn(|_| vec![0u8; w]);
        for j in 0..page.paper.rows() {
            for (plane, rows) in planes.iter_mut().zip(&page.planes) {
                match &rows[j] {
                    Some(packed) => {
                        unpack_row(packed, &mut levels);
                        for (dst, &l) in plane.iter_mut().zip(&levels) {
                            *dst = l.min(dcpt700w_protocol::consts::MAX_LEVEL);
                        }
                    }
                    None => plane.fill(0),
                }
            }
            buf.push_row([&planes[0], &planes[1], &planes[2], &planes[3]])
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        }
        writer.write_page(&buf)?;
    }
    writer.finish()
}
