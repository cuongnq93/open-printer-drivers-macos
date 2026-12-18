//! Chuyển màu RGB → CMYK và đường cong mực. Thông số riêng của từng máy in do driver truyền vào.

/// Thông số mực của một máy in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InkConfig {
    /// Số mũ của đường cong mực: lớn hơn 1 thì vùng trung tính nhạt hơn, bù loang giọt mực.
    pub gamma: f32,
    /// Lượng mực tối đa của một plane (0..=255).
    pub limit: u8,
    /// Tỷ lệ phần xám chung của C/M/Y được thay bằng K (1.0 = thay hoàn toàn).
    pub gcr: f32,
}

/// Đường cong mực dựng sẵn thành bảng tra 256 phần tử từ một `InkConfig`.
#[derive(Debug, Clone)]
pub struct InkCurve {
    table: [u8; 256],
    gcr: f32,
}

impl InkCurve {
    pub fn new(cfg: InkConfig) -> Self {
        let table = std::array::from_fn(|i| {
            let x = i as f32 / 255.0;
            (cfg.limit as f32 * x.powf(cfg.gamma)).round() as u8
        });
        Self {
            table,
            gcr: cfg.gcr,
        }
    }

    /// Lượng mực 0..=limit sau khi áp đường cong.
    pub fn apply(&self, ink: u8) -> u8 {
        self.table[ink as usize]
    }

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
