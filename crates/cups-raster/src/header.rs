use crate::RasterError;

pub const HEADER_LEN: usize = 1796;

pub const CSPACE_W: u32 = 0;
pub const CSPACE_RGB: u32 = 1;
pub const CSPACE_SW: u32 = 18;
pub const CSPACE_SRGB: u32 = 19;

const OFF_HW_RESOLUTION: usize = 276;
const OFF_IMAGING_BBOX: usize = 284;
const OFF_NUM_COPIES: usize = 340;
const OFF_PAGE_SIZE: usize = 352;
const OFF_WIDTH: usize = 372;
const OFF_HEIGHT: usize = 376;
const OFF_BITS_PER_COLOR: usize = 384;
const OFF_BITS_PER_PIXEL: usize = 388;
const OFF_BYTES_PER_LINE: usize = 392;
const OFF_COLOR_ORDER: usize = 396;
const OFF_COLOR_SPACE: usize = 400;
const OFF_PAGE_SIZE_NAME: usize = 1732;
const STR_LEN: usize = 64;
/// Maximum width/height (pixels), so that a corrupt header cannot cause an oversized allocation.
const MAX_DIMENSION: u32 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    Big,
    Little,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageHeader {
    pub hw_resolution: [u32; 2],
    pub imaging_bbox: [u32; 4],
    pub num_copies: u32,
    pub page_size: [u32; 2],
    pub width: u32,
    pub height: u32,
    pub bits_per_color: u32,
    pub bits_per_pixel: u32,
    pub bytes_per_line: u32,
    pub color_order: u32,
    pub color_space: u32,
    pub page_size_name: String,
}

fn get(buf: &[u8], off: usize, e: Endian) -> u32 {
    let b: [u8; 4] = buf[off..off + 4].try_into().unwrap();
    match e {
        Endian::Big => u32::from_be_bytes(b),
        Endian::Little => u32::from_le_bytes(b),
    }
}

fn put(buf: &mut [u8], off: usize, v: u32, e: Endian) {
    let b = match e {
        Endian::Big => v.to_be_bytes(),
        Endian::Little => v.to_le_bytes(),
    };
    buf[off..off + 4].copy_from_slice(&b);
}

impl PageHeader {
    pub(crate) fn parse(buf: &[u8], e: Endian) -> Result<Self, RasterError> {
        assert_eq!(buf.len(), HEADER_LEN);
        let name = &buf[OFF_PAGE_SIZE_NAME..OFF_PAGE_SIZE_NAME + STR_LEN];
        let end = name.iter().position(|&b| b == 0).unwrap_or(STR_LEN);
        let h = PageHeader {
            hw_resolution: [
                get(buf, OFF_HW_RESOLUTION, e),
                get(buf, OFF_HW_RESOLUTION + 4, e),
            ],
            imaging_bbox: [
                get(buf, OFF_IMAGING_BBOX, e),
                get(buf, OFF_IMAGING_BBOX + 4, e),
                get(buf, OFF_IMAGING_BBOX + 8, e),
                get(buf, OFF_IMAGING_BBOX + 12, e),
            ],
            num_copies: get(buf, OFF_NUM_COPIES, e),
            page_size: [get(buf, OFF_PAGE_SIZE, e), get(buf, OFF_PAGE_SIZE + 4, e)],
            width: get(buf, OFF_WIDTH, e),
            height: get(buf, OFF_HEIGHT, e),
            bits_per_color: get(buf, OFF_BITS_PER_COLOR, e),
            bits_per_pixel: get(buf, OFF_BITS_PER_PIXEL, e),
            bytes_per_line: get(buf, OFF_BYTES_PER_LINE, e),
            color_order: get(buf, OFF_COLOR_ORDER, e),
            color_space: get(buf, OFF_COLOR_SPACE, e),
            page_size_name: String::from_utf8_lossy(&name[..end]).into_owned(),
        };
        h.validate()?;
        Ok(h)
    }

    fn validate(&self) -> Result<(), RasterError> {
        if self.color_order != 0 {
            return Err(RasterError::Unsupported(format!(
                "cupsColorOrder={} (only chunky = 0 is supported)",
                self.color_order
            )));
        }
        if self.width == 0 || self.height == 0 {
            return Err(RasterError::Unsupported(format!(
                "page size {}x{}",
                self.width, self.height
            )));
        }
        if self.width > MAX_DIMENSION || self.height > MAX_DIMENSION {
            return Err(RasterError::Unsupported(format!(
                "page size {}x{} exceeds the limit {MAX_DIMENSION}",
                self.width, self.height
            )));
        }
        if self.bits_per_pixel == 0 || !self.bits_per_pixel.is_multiple_of(8) {
            return Err(RasterError::Unsupported(format!(
                "cupsBitsPerPixel={}",
                self.bits_per_pixel
            )));
        }
        let expected = self.width as u64 * self.bits_per_pixel as u64 / 8;
        if self.bytes_per_line as u64 != expected {
            return Err(RasterError::Unsupported(format!(
                "cupsBytesPerLine={} (expected {expected})",
                self.bytes_per_line
            )));
        }
        Ok(())
    }

    pub fn bytes_per_pixel(&self) -> usize {
        (self.bits_per_pixel / 8) as usize
    }

    /// Byte used to fill "the rest of the line" in v2 compression: white is 0xFF for additive colour spaces.
    pub(crate) fn blank_byte(&self) -> u8 {
        match self.color_space {
            0 | 1 | 17 | 18 | 19 | 20 => 0xFF,
            _ => 0x00,
        }
    }

    pub fn to_bytes(&self, e: Endian) -> Vec<u8> {
        let mut b = vec![0u8; HEADER_LEN];
        put(&mut b, OFF_HW_RESOLUTION, self.hw_resolution[0], e);
        put(&mut b, OFF_HW_RESOLUTION + 4, self.hw_resolution[1], e);
        for (i, v) in self.imaging_bbox.iter().enumerate() {
            put(&mut b, OFF_IMAGING_BBOX + 4 * i, *v, e);
        }
        put(&mut b, OFF_NUM_COPIES, self.num_copies, e);
        put(&mut b, OFF_PAGE_SIZE, self.page_size[0], e);
        put(&mut b, OFF_PAGE_SIZE + 4, self.page_size[1], e);
        put(&mut b, OFF_WIDTH, self.width, e);
        put(&mut b, OFF_HEIGHT, self.height, e);
        put(&mut b, OFF_BITS_PER_COLOR, self.bits_per_color, e);
        put(&mut b, OFF_BITS_PER_PIXEL, self.bits_per_pixel, e);
        put(&mut b, OFF_BYTES_PER_LINE, self.bytes_per_line, e);
        put(&mut b, OFF_COLOR_ORDER, self.color_order, e);
        put(&mut b, OFF_COLOR_SPACE, self.color_space, e);
        let name = self.page_size_name.as_bytes();
        let n = name.len().min(STR_LEN - 1);
        b[OFF_PAGE_SIZE_NAME..OFF_PAGE_SIZE_NAME + n].copy_from_slice(&name[..n]);
        b
    }
}
