//! CUPS filter: CUPS Raster 600x300 → luồng lệnh Brother DCP-T700W.
#![forbid(unsafe_code)]

pub mod setup;

use brcmd::{EncodeError, JobWriter, PageBuffer};
use brimage::{ColorPipeline, SimplePipeline};
use cups_raster::{RasterError, RasterReader};
use setup::{PageSetup, TOP_MARGIN_ROWS};
use std::fmt;
use std::io::{self, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};

/// Số mức giọt của máy in (docs/protocol.md §7).
pub const LEVELS: u8 = 5;

#[derive(Debug)]
pub enum FilterError {
    Raster(RasterError),
    Setup(String),
    Encode(EncodeError),
    Io(io::Error),
}

impl fmt::Display for FilterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FilterError::Raster(e) => write!(f, "raster: {e}"),
            FilterError::Setup(m) => write!(f, "{m}"),
            FilterError::Encode(e) => write!(f, "mã hoá: {e}"),
            FilterError::Io(e) => write!(f, "ghi dữ liệu: {e}"),
        }
    }
}

impl std::error::Error for FilterError {}

impl From<RasterError> for FilterError {
    fn from(e: RasterError) -> Self {
        FilterError::Raster(e)
    }
}

impl From<EncodeError> for FilterError {
    fn from(e: EncodeError) -> Self {
        FilterError::Encode(e)
    }
}

impl From<io::Error> for FilterError {
    fn from(e: io::Error) -> Self {
        FilterError::Io(e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Completed { pages: usize },
    Cancelled { pages: usize },
}

/// Đọc raster từ `input`, ghi luồng lệnh vào `output`. Khi `cancel` bật: bỏ trang đang dựng,
/// kết thúc job đúng cách (spec §12.6). Thông báo cho CUPS ghi vào `log` (dòng `INFO:`).
pub fn run<R: Read, W: Write>(
    input: R,
    output: W,
    cancel: &AtomicBool,
    log: &mut dyn Write,
) -> Result<Outcome, FilterError> {
    let mut reader = RasterReader::new(BufReader::new(input))?;
    let mut job = JobWriter::new(output);
    let mut pages = 0;
    let cancelled = 'job: loop {
        if cancel.load(Ordering::Relaxed) {
            break 'job true;
        }
        let Some(header) = reader.next_page()? else {
            break 'job false;
        };
        let setup = PageSetup::from_header(&header).map_err(FilterError::Setup)?;
        let _ = writeln!(
            log,
            "INFO: Trang {}: {:?}, {:?}",
            pages + 1,
            setup.paper,
            setup.mode
        );
        let width = setup.paper.width();
        let mut pipeline = SimplePipeline::new(width, setup.format, LEVELS);
        let mut page = PageBuffer::new(setup.paper, setup.mode);
        let mut cropped = vec![255u8; width * setup.bytes_per_pixel];
        for _ in 0..TOP_MARGIN_ROWS {
            if reader.read_line()?.is_none() {
                break;
            }
        }
        for _ in 0..setup.paper.rows() {
            if cancel.load(Ordering::Relaxed) {
                break 'job true;
            }
            match reader.read_line()? {
                Some(line) => setup.crop_into(line, &mut cropped),
                None => cropped.fill(255),
            }
            let planes = pipeline.process_line(&cropped);
            page.push_row([planes.c, planes.m, planes.y, planes.k])?;
        }
        job.write_page(&page)?;
        pages += 1;
    };
    job.finish()?;
    Ok(if cancelled {
        Outcome::Cancelled { pages }
    } else {
        Outcome::Completed { pages }
    })
}
