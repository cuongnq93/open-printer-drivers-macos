#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    A4,
    Letter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Color,
    Mono,
}

impl Paper {
    /// Width of the printable area, in 600 dpi pixels (`W`).
    pub fn width(self) -> usize {
        match self {
            Paper::A4 => 4808,
            Paper::Letter => 4952,
        }
    }

    /// Height of the printable area, in 600 dpi lines (`H`).
    pub fn height_lines(self) -> u32 {
        match self {
            Paper::A4 => 6868,
            Paper::Letter => 6452,
        }
    }

    /// Number of 300 dpi print rows (`H / 2`).
    pub fn rows(self) -> usize {
        (self.height_lines() / 2) as usize
    }
}

/// `PAGE_HDR` of A4 Color (docs/protocol.md §3). Other variants differ by only a few bytes (§4).
const BASE: [u8; 50] = [
    0x52, 0x02, 0x01, 0x49, 0x41, 0x4D, 0x08, 0x44, 0x00, 0x4E, 0x04, 0x00, 0x4E, 0x05, 0x00, 0x50,
    0x80, 0x00, 0xD1, 0x54, 0x03, 0x73, 0x01, 0x53, 0x4A, 0x00, 0x49, 0x00, 0x49, 0x00, 0x49, 0x00,
    0x79, 0x00, 0x55, 0x53, 0x04, 0x00, 0x02, 0x01, 0x00, 0x51, 0x59, 0x00, 0x00, 0x58, 0x00, 0x00,
    0x49, 0x41,
];

const fn make_header(letter: bool, mono: bool) -> [u8; 50] {
    let mut h = BASE;
    if mono {
        h[4] = 0x40;
        h[17] = 0x01;
        h[49] = 0x40;
    }
    if letter {
        h[22] = 0x00;
        h[26] = 0x4B;
        h[28] = 0x4A;
        h[30] = 0x4B;
    }
    h
}

const HDR_A4_COLOR: [u8; 50] = make_header(false, false);
const HDR_A4_MONO: [u8; 50] = make_header(false, true);
const HDR_LETTER_COLOR: [u8; 50] = make_header(true, false);
const HDR_LETTER_MONO: [u8; 50] = make_header(true, true);

pub fn page_header(paper: Paper, mode: Mode) -> &'static [u8; 50] {
    match (paper, mode) {
        (Paper::A4, Mode::Color) => &HDR_A4_COLOR,
        (Paper::A4, Mode::Mono) => &HDR_A4_MONO,
        (Paper::Letter, Mode::Color) => &HDR_LETTER_COLOR,
        (Paper::Letter, Mode::Mono) => &HDR_LETTER_MONO,
    }
}

/// Recognises (size, mode) from the 50 bytes of `PAGE_HDR`.
pub(crate) fn identify_header(bytes: &[u8]) -> Option<(Paper, Mode)> {
    [Paper::A4, Paper::Letter]
        .into_iter()
        .flat_map(|p| [(p, Mode::Color), (p, Mode::Mono)])
        .find(|&(p, m)| page_header(p, m)[..] == *bytes)
}
