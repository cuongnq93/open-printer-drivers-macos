//! Floyd-Steinberg error diffusion for one plane, multi-level.

/// Full ink (255) in units of 1/16 ink level.
const FULL: i32 = 255 * 16;

pub struct Diffuser {
    levels: u8,
    /// Accumulated error in units of 1/16 ink level; one padding cell on each side.
    cur: Vec<i32>,
    next: Vec<i32>,
    out: Vec<u8>,
}

impl Diffuser {
    pub fn new(width: usize, levels: u8) -> Self {
        assert!(levels >= 2, "levels must be >= 2");
        Self {
            levels,
            cur: vec![0; width + 2],
            next: vec![0; width + 2],
            out: vec![0; width],
        }
    }

    /// `ink`: ink amount 0..=255 of each pixel in the line.
    pub fn process(&mut self, ink: &[u8]) {
        assert_eq!(ink.len(), self.out.len());
        let max_q = (self.levels - 1) as i32;
        for (x, &v) in ink.iter().enumerate() {
            let val = v as i32 * 16 + self.cur[x + 1];
            let q = (val * max_q + FULL / 2).div_euclid(FULL).clamp(0, max_q);
            let e = val - q * FULL / max_q;
            self.out[x] = q as u8;
            self.cur[x + 2] += e * 7 / 16;
            self.next[x] += e * 3 / 16;
            self.next[x + 1] += e * 5 / 16;
            self.next[x + 2] += e / 16;
        }
        std::mem::swap(&mut self.cur, &mut self.next);
        self.next.fill(0);
    }

    pub fn output(&self) -> &[u8] {
        &self.out
    }

    pub fn reset(&mut self) {
        self.cur.fill(0);
        self.next.fill(0);
    }
}
