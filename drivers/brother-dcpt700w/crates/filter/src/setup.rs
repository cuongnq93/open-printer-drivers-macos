//! Từ header raster suy ra khổ giấy, chế độ màu và cách cắt theo vùng in (spec §12.1–12.3).
use cups_raster::{PageHeader, CSPACE_RGB, CSPACE_SRGB, CSPACE_SW, CSPACE_W};
use dcpt700w_protocol::{Mode, Paper};
use halftone::InputFormat;

/// Lề trái: 9 pt ở 600 dpi.
pub const LEFT_MARGIN_PX: usize = 75;
/// Lề trên: ⌊9 pt × 300 / 72⌋ hàng 300 dpi.
pub const TOP_MARGIN_ROWS: usize = 37;
pub const HW_RESOLUTION: [u32; 2] = [600, 300];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageSetup {
    pub paper: Paper,
    pub mode: Mode,
    pub format: InputFormat,
    pub bytes_per_pixel: usize,
    /// Số px cột đầu mỗi dòng raster phải bỏ (lề trái trừ gốc raster).
    pub left_crop_px: usize,
    /// Số dòng đầu raster phải bỏ (lề trên trừ gốc raster).
    pub top_skip_rows: usize,
}

impl PageSetup {
    pub fn from_header(h: &PageHeader) -> Result<Self, String> {
        if h.hw_resolution != HW_RESOLUTION {
            return Err(format!(
                "độ phân giải {}x{} dpi không được hỗ trợ (cần 600x300)",
                h.hw_resolution[0], h.hw_resolution[1]
            ));
        }
        if h.bits_per_color != 8 {
            return Err(format!(
                "cupsBitsPerColor={} không được hỗ trợ (cần 8)",
                h.bits_per_color
            ));
        }
        if h.color_order != 0 {
            return Err(format!(
                "cupsColorOrder={} không được hỗ trợ (cần 0, chunky)",
                h.color_order
            ));
        }
        let near = |a: u32, b: u32| a.abs_diff(b) <= 1;
        let [pw, ph] = h.page_size;
        let paper = if near(pw, 595) && near(ph, 842) {
            Paper::A4
        } else if near(pw, 612) && near(ph, 792) {
            Paper::Letter
        } else {
            return Err(format!(
                "khổ giấy {pw}x{ph} pt không được hỗ trợ (chỉ A4, Letter)"
            ));
        };
        let (mode, format, bytes_per_pixel) = match (h.color_space, h.bits_per_pixel) {
            (CSPACE_RGB | CSPACE_SRGB, 24) => (Mode::Color, InputFormat::Rgb8, 3),
            (CSPACE_W | CSPACE_SW, 8) => (Mode::Mono, InputFormat::Gray8, 1),
            (cs, bpp) => {
                return Err(format!(
                    "không gian màu {cs} với {bpp} bit/pixel không được hỗ trợ"
                ))
            }
        };
        // Gốc raster: góc trang nếu bbox rỗng, ngược lại góc trên trái của vùng in
        // (bbox CUPS là [trái, dưới, phải, trên], đơn vị pt, gốc ở góc dưới trái).
        let (origin_x, origin_y) = if h.imaging_bbox == [0; 4] {
            (0, 0)
        } else {
            (
                h.imaging_bbox[0] as usize,
                (ph as usize).saturating_sub(h.imaging_bbox[3] as usize),
            )
        };
        Ok(Self {
            paper,
            mode,
            format,
            bytes_per_pixel,
            left_crop_px: LEFT_MARGIN_PX.saturating_sub(origin_x * 600 / 72),
            top_skip_rows: TOP_MARGIN_ROWS.saturating_sub(origin_y * 300 / 72),
        })
    }

    /// Cắt một dòng raster (trang đầy đủ) theo vùng in; phần thiếu độn trắng (255).
    /// `out` dài `paper.width() × bytes_per_pixel`.
    pub fn crop_into(&self, line: &[u8], out: &mut [u8]) {
        let start = self.left_crop_px * self.bytes_per_pixel;
        let avail = line.len().saturating_sub(start).min(out.len());
        if avail > 0 {
            out[..avail].copy_from_slice(&line[start..start + avail]);
        }
        out[avail..].fill(255);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(bpp: usize) -> PageSetup {
        PageSetup {
            paper: Paper::A4,
            mode: Mode::Mono,
            format: InputFormat::Gray8,
            bytes_per_pixel: bpp,
            left_crop_px: LEFT_MARGIN_PX,
            top_skip_rows: TOP_MARGIN_ROWS,
        }
    }

    #[test]
    fn crop_skips_left_margin_and_pads() {
        let line: Vec<u8> = (0..100).collect();
        let mut out = [0u8; 40];
        setup(1).crop_into(&line, &mut out);
        assert_eq!(&out[..25], &line[75..100]);
        assert!(out[25..].iter().all(|&b| b == 255));
    }

    #[test]
    fn crop_of_line_shorter_than_margin_is_white() {
        let mut out = [0u8; 6];
        setup(3).crop_into(&[0u8; 30], &mut out);
        assert_eq!(out, [255; 6]);
    }

    fn header(size: [u32; 2], bbox: [u32; 4]) -> PageHeader {
        PageHeader {
            hw_resolution: HW_RESOLUTION,
            page_size: size,
            bits_per_color: 8,
            bits_per_pixel: 8,
            color_space: CSPACE_W,
            imaging_bbox: bbox,
            ..Default::default()
        }
    }

    #[test]
    fn full_page_raster_crops_margins() {
        let s = PageSetup::from_header(&header([595, 842], [0; 4])).unwrap();
        assert_eq!((s.left_crop_px, s.top_skip_rows), (75, 37));
    }

    #[test]
    fn imageable_area_raster_is_not_cropped() {
        let a4 = PageSetup::from_header(&header([595, 842], [9, 9, 586, 833])).unwrap();
        assert_eq!((a4.left_crop_px, a4.top_skip_rows), (0, 0));
        let lt = PageSetup::from_header(&header([612, 792], [9, 9, 603, 783])).unwrap();
        assert_eq!((lt.left_crop_px, lt.top_skip_rows), (0, 0));
    }

    #[test]
    fn rejects_non_chunky_color_order() {
        let mut h = header([595, 842], [0; 4]);
        h.color_order = 1;
        assert!(PageSetup::from_header(&h).is_err());
    }
}
