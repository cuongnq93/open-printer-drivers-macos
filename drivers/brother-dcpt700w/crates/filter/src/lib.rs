//! CUPS filter: CUPS Raster 600x300 -> Brother DCP-T700W command stream.
//! Protocol notes: drivers/brother-dcpt700w/docs/protocol.md.
#![forbid(unsafe_code)]

pub mod setup;

use cups_raster::{RasterError, RasterReader};
use dcpt700w_protocol::{EncodeError, JobWriter, PageBuffer};
use halftone::{ColorPipeline, SimplePipeline};
use setup::PageSetup;
use std::fmt;
use std::io::{self, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};

/// Number of drop levels of the printer (docs/protocol.md §7).
pub const LEVELS: u8 = 5;

/// Ink parameters of the DCP-T700W (values tuned by test prints).
///
/// `limit` 242 keeps solid areas mixing drop levels 3 and 4 like the original filter (about 80% level 4),
/// which avoids excess ink on plain paper.
pub const INK: halftone::color::InkConfig = halftone::color::InkConfig {
    gamma: 1.4,
    limit: 242,
    gcr: 1.0,
};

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
            FilterError::Encode(e) => write!(f, "encode: {e}"),
            FilterError::Io(e) => write!(f, "write: {e}"),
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

/// Reads raster from `input` and writes the command stream to `output`. When `cancel` is set: drops the page being built and
/// ends the job properly. Messages for CUPS are written to `log` (`INFO:` lines).
pub fn run<R: Read, W: Write>(
    input: R,
    output: W,
    cancel: &AtomicBool,
    log: &mut dyn Write,
) -> Result<Outcome, FilterError> {
    let mut reader = RasterReader::new(BufReader::new(input))?;
    let mut job = JobWriter::new(output);
    let mut pages = 0;
    match process_pages(&mut reader, &mut job, cancel, log, &mut pages) {
        Ok(cancelled) => {
            job.finish()?;
            Ok(if cancelled {
                Outcome::Cancelled { pages }
            } else {
                Outcome::Completed { pages }
            })
        }
        Err(e) => {
            // A job that has started must still be ended properly (best-effort).
            if job.has_started() {
                let _ = job.finish();
            }
            // Errors after SIGTERM (upstream died, broken pipe) are only a consequence of the cancellation.
            if cancel.load(Ordering::Relaxed) {
                Ok(Outcome::Cancelled { pages })
            } else {
                Err(e)
            }
        }
    }
}

/// Returns `true` if cancelled midway.
fn process_pages<R: Read, W: Write>(
    reader: &mut RasterReader<BufReader<R>>,
    job: &mut JobWriter<W>,
    cancel: &AtomicBool,
    log: &mut dyn Write,
    pages: &mut usize,
) -> Result<bool, FilterError> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(true);
        }
        let Some(header) = reader.next_page()? else {
            return Ok(false);
        };
        let setup = PageSetup::from_header(&header).map_err(FilterError::Setup)?;
        let _ = writeln!(
            log,
            "INFO: Page {}: {:?}, {:?}, raster {}x{}, skipping {} columns, {} leading rows",
            *pages + 1,
            setup.paper,
            setup.mode,
            header.width,
            header.height,
            setup.left_crop_px,
            setup.top_skip_rows
        );
        let width = setup.paper.width();
        let mut pipeline = SimplePipeline::new(width, setup.format, LEVELS, INK);
        let mut page = PageBuffer::new(setup.paper, setup.mode);
        let mut cropped = vec![255u8; width * setup.bytes_per_pixel];
        for _ in 0..setup.top_skip_rows {
            if reader.read_line()?.is_none() {
                break;
            }
        }
        for _ in 0..setup.paper.rows() {
            if cancel.load(Ordering::Relaxed) {
                return Ok(true);
            }
            match reader.read_line()? {
                Some(line) => setup.crop_into(line, &mut cropped),
                None => cropped.fill(255),
            }
            let planes = pipeline.process_line(&cropped);
            page.push_row([planes.c, planes.m, planes.y, planes.k])?;
        }
        job.write_page(&page)?;
        *pages += 1;
    }
}
