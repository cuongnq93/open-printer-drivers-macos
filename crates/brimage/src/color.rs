//! Chuyển màu đơn giản cho v1. Các hằng số được tinh chỉnh bằng in thử.
use std::sync::OnceLock;

/// Số mũ của đường cong mực: lớn hơn 1 thì vùng trung tính nhạt hơn, bù cho hiện tượng loang giọt mực.
pub const INK_GAMMA: f32 = 1.4;
/// Tỷ lệ phần xám chung của C/M/Y được thay bằng K (1.0 = thay hoàn toàn).
pub const GCR: f32 = 1.0;
/// Lượng mực tối đa của một plane (0..=255). Nhỏ hơn 255 để vùng đặc dùng xen mức 3 và 4
/// như filter gốc (~80% mức 4), tránh thừa mực trên giấy thường (spec §12.5).
pub const INK_LIMIT: u8 = 242;

fn ink_table() -> &'static [u8; 256] {
    static TABLE: OnceLock<[u8; 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        std::array::from_fn(|i| {
            let x = i as f32 / 255.0;
            (INK_LIMIT as f32 * x.powf(INK_GAMMA)).round() as u8
        })
    })
}

/// Lượng mực 0..=INK_LIMIT sau khi áp đường cong.
pub fn ink_curve(ink: u8) -> u8 {
    ink_table()[ink as usize]
}

pub fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> [u8; 4] {
    let (c, m, y) = (255 - r, 255 - g, 255 - b);
    let k = (c.min(m).min(y) as f32 * GCR).round() as u8;
    [
        ink_curve(c - k),
        ink_curve(m - k),
        ink_curve(y - k),
        ink_curve(k),
    ]
}
