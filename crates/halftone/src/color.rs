//! RGB -> CMYK conversion and the ink curve. Printer-specific parameters are supplied by the driver.

/// Ink parameters of one printer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InkConfig {
    /// Exponent of the ink curve: above 1 makes neutral areas lighter, compensating for ink dot gain.
    pub gamma: f32,
    /// Maximum ink amount of one plane (0..=255).
    pub limit: u8,
    /// Fraction of the common C/M/Y grey replaced by K (1.0 = fully replaced).
    pub gcr: f32,
}

/// Ink curve precomputed into a 256-entry lookup table from an `InkConfig`.
#[derive(Debug, Clone)]
pub struct InkCurve {
    table: [u8; 256],
    gcr: f32,
}

impl InkCurve {
    /// Builds the lookup table from `cfg`; panics if `cfg.gcr` is outside 0..=1.
    pub fn new(cfg: InkConfig) -> Self {
        assert!((0.0..=1.0).contains(&cfg.gcr), "gcr must be in 0..=1");
        let table = std::array::from_fn(|i| {
            let x = i as f32 / 255.0;
            (cfg.limit as f32 * x.powf(cfg.gamma)).round() as u8
        });
        Self {
            table,
            gcr: cfg.gcr,
        }
    }

    /// Ink amount 0..=limit after applying the curve.
    pub fn apply(&self, ink: u8) -> u8 {
        self.table[ink as usize]
    }

    /// Converts RGB to CMYK ink amounts, replacing a `gcr` fraction of the common C/M/Y grey with K.
    pub fn rgb_to_cmyk(&self, r: u8, g: u8, b: u8) -> [u8; 4] {
        let (c, m, y) = (255 - r, 255 - g, 255 - b);
        let k = (c.min(m).min(y) as f32 * self.gcr).round() as u8;
        [
            self.apply(c - k),
            self.apply(m - k),
            self.apply(y - k),
            self.apply(k),
        ]
    }
}
