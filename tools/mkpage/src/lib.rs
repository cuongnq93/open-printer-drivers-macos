//! Generates PPM (P6) test images with known pixels, used as input for the original filter.
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    White,
    Black,
    Cyan,
    Magenta,
    Yellow,
    Red,
    Green,
    Blue,
    GrayRamp,
    Dot,
    Rect,
    HLine,
}

pub const DOT: (u32, u32) = (100, 200);
/// (x0, y0, x1, y1), x1 and y1 are exclusive.
pub const RECT: (u32, u32, u32, u32) = (600, 1200, 1200, 1800);
pub const HLINE_Y: u32 = 300;

const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

impl Pattern {
    pub const ALL: [Pattern; 12] = [
        Pattern::White,
        Pattern::Black,
        Pattern::Cyan,
        Pattern::Magenta,
        Pattern::Yellow,
        Pattern::Red,
        Pattern::Green,
        Pattern::Blue,
        Pattern::GrayRamp,
        Pattern::Dot,
        Pattern::Rect,
        Pattern::HLine,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Pattern::White => "white",
            Pattern::Black => "black",
            Pattern::Cyan => "cyan",
            Pattern::Magenta => "magenta",
            Pattern::Yellow => "yellow",
            Pattern::Red => "red",
            Pattern::Green => "green",
            Pattern::Blue => "blue",
            Pattern::GrayRamp => "grayramp",
            Pattern::Dot => "dot",
            Pattern::Rect => "rect",
            Pattern::HLine => "hline",
        }
    }

    pub fn from_name(s: &str) -> Option<Pattern> {
        Self::ALL.into_iter().find(|p| p.name() == s)
    }
}

/// Colour of the pixel (x, y) in an image `w` wide.
pub fn pixel(p: Pattern, x: u32, y: u32, w: u32) -> [u8; 3] {
    match p {
        Pattern::White => WHITE,
        Pattern::Black => BLACK,
        Pattern::Cyan => [0, 255, 255],
        Pattern::Magenta => [255, 0, 255],
        Pattern::Yellow => [255, 255, 0],
        Pattern::Red => [255, 0, 0],
        Pattern::Green => [0, 255, 0],
        Pattern::Blue => [0, 0, 255],
        Pattern::GrayRamp => {
            let step = (x as u64 * 256 / w as u64).min(255) as u8;
            let v = 255 - step;
            [v, v, v]
        }
        Pattern::Dot => {
            if (x, y) == DOT {
                BLACK
            } else {
                WHITE
            }
        }
        Pattern::Rect => {
            let (x0, y0, x1, y1) = RECT;
            if x >= x0 && x < x1 && y >= y0 && y < y1 {
                BLACK
            } else {
                WHITE
            }
        }
        Pattern::HLine => {
            if y == HLINE_Y {
                BLACK
            } else {
                WHITE
            }
        }
    }
}

pub fn write_ppm<W: Write>(out: &mut W, p: Pattern, w: u32, h: u32) -> io::Result<()> {
    write!(out, "P6\n{} {}\n255\n", w, h)?;
    let mut row = vec![0u8; w as usize * 3];
    for y in 0..h {
        for x in 0..w {
            let i = x as usize * 3;
            row[i..i + 3].copy_from_slice(&pixel(p, x, y, w));
        }
        out.write_all(&row)?;
    }
    Ok(())
}
