//! Từ header raster suy ra khổ giấy, chế độ màu và cách cắt theo vùng in (spec §12.1–12.3).
use brcmd::{Mode, Paper};
use brimage::InputFormat;
use cups_raster::{PageHeader, CSPACE_RGB, CSPACE_SRGB, CSPACE_SW, CSPACE_W};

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
        Ok(Self {
            paper,
            mode,
            format,
            bytes_per_pixel,
        })
    }

    /// Cắt một dòng raster (trang đầy đủ) theo vùng in; phần thiếu độn trắng (255).
    /// `out` dài `paper.width() × bytes_per_pixel`.
    pub fn crop_into(&self, line: &[u8], out: &mut [u8]) {
        let start = LEFT_MARGIN_PX * self.bytes_per_pixel;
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
}
