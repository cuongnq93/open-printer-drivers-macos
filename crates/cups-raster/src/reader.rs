use crate::header::{Endian, PageHeader, HEADER_LEN};
use crate::RasterError;
use std::io::Read;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    V2,
    V3,
}

pub struct RasterReader<R: Read> {
    inner: R,
    endian: Endian,
    version: Version,
    header: Option<PageHeader>,
    rows_left: u32,
    repeat_left: u8,
    line: Vec<u8>,
    run_pixel: Vec<u8>,
}

impl<R: Read> RasterReader<R> {
    pub fn new(mut inner: R) -> Result<Self, RasterError> {
        let mut sync = [0u8; 4];
        let n = read_full(&mut inner, &mut sync)?;
        let (endian, version) =
            match &sync[..n] {
                b"RaSt" | b"tSaR" => return Err(RasterError::Unsupported(
                    "CUPS Raster v1 (RaSt) is not supported; only v2 (RaS2) and v3 (RaS3) are supported"
                        .into(),
                )),
                b"RaS2" => (Endian::Big, Version::V2),
                b"2SaR" => (Endian::Little, Version::V2),
                b"RaS3" => (Endian::Big, Version::V3),
                b"3SaR" => (Endian::Little, Version::V3),
                _ => return Err(RasterError::BadSync(sync)),
            };
        Ok(Self {
            inner,
            endian,
            version,
            header: None,
            rows_left: 0,
            repeat_left: 0,
            line: Vec::new(),
            run_pixel: Vec::new(),
        })
    }

    pub fn version(&self) -> Version {
        self.version
    }

    pub fn endian(&self) -> Endian {
        self.endian
    }

    pub fn next_page(&mut self) -> Result<Option<PageHeader>, RasterError> {
        while self.read_line()?.is_some() {}
        let mut buf = vec![0u8; HEADER_LEN];
        match read_full(&mut self.inner, &mut buf)? {
            0 => return Ok(None),
            HEADER_LEN => {}
            _ => return Err(RasterError::Truncated),
        }
        let h = PageHeader::parse(&buf, self.endian)?;
        self.rows_left = h.height;
        self.repeat_left = 0;
        self.line = vec![0u8; h.bytes_per_line as usize];
        self.run_pixel = vec![0u8; h.bytes_per_pixel()];
        self.header = Some(h.clone());
        Ok(Some(h))
    }

    pub fn read_line(&mut self) -> Result<Option<&[u8]>, RasterError> {
        if self.header.is_none() || self.rows_left == 0 {
            return Ok(None);
        }
        match self.version {
            Version::V3 => self.inner.read_exact(&mut self.line)?,
            Version::V2 => {
                if self.repeat_left > 0 {
                    self.repeat_left -= 1;
                } else {
                    self.repeat_left = self.read_u8()?;
                    self.decode_v2_line()?;
                }
            }
        }
        self.rows_left -= 1;
        Ok(Some(&self.line))
    }

    fn read_u8(&mut self) -> Result<u8, RasterError> {
        let mut b = [0u8; 1];
        self.inner.read_exact(&mut b)?;
        Ok(b[0])
    }

    fn decode_v2_line(&mut self) -> Result<(), RasterError> {
        let h = self.header.as_ref().expect("header already read");
        let bpp = h.bytes_per_pixel();
        let blank = h.blank_byte();
        let n = self.line.len();
        let mut pos = 0;
        while pos < n {
            let c = self.read_u8()?;
            if c == 128 {
                self.line[pos..].fill(blank);
                pos = n;
            } else if c < 128 {
                let len = (c as usize + 1) * bpp;
                if pos + len > n {
                    return Err(RasterError::Corrupt(format!(
                        "run of {len} bytes overruns the line at {pos}"
                    )));
                }
                self.inner.read_exact(&mut self.run_pixel)?;
                for chunk in self.line[pos..pos + len].chunks_exact_mut(bpp) {
                    chunk.copy_from_slice(&self.run_pixel);
                }
                pos += len;
            } else {
                let len = (257 - c as usize) * bpp;
                if pos + len > n {
                    return Err(RasterError::Corrupt(format!(
                        "literal of {len} bytes overruns the line at {pos}"
                    )));
                }
                self.inner.read_exact(&mut self.line[pos..pos + len])?;
                pos += len;
            }
        }
        Ok(())
    }
}

/// Reads until `buf` is full or the stream ends. Returns the number of bytes read.
fn read_full<R: Read>(r: &mut R, buf: &mut [u8]) -> Result<usize, RasterError> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(n)
}
