use brimage::color::{ink_curve, rgb_to_cmyk};
use brimage::dither::Diffuser;
use brimage::{ColorPipeline, InputFormat, SimplePipeline};

#[test]
fn color_conversion_primaries() {
    assert_eq!(rgb_to_cmyk(255, 255, 255), [0, 0, 0, 0]);
    assert_eq!(rgb_to_cmyk(0, 0, 0), [0, 0, 0, 255]);
    assert_eq!(rgb_to_cmyk(0, 255, 255), [255, 0, 0, 0]);
    assert_eq!(rgb_to_cmyk(255, 0, 255), [0, 255, 0, 0]);
    assert_eq!(rgb_to_cmyk(255, 255, 0), [0, 0, 255, 0]);
    // Xám trung tính chỉ dùng K
    let [c, m, y, k] = rgb_to_cmyk(128, 128, 128);
    assert_eq!((c, m, y), (0, 0, 0));
    assert_eq!(k, ink_curve(127));
}

#[test]
fn ink_curve_endpoints_and_monotonic() {
    assert_eq!(ink_curve(0), 0);
    assert_eq!(ink_curve(255), 255);
    for v in 1..=255u8 {
        assert!(ink_curve(v) >= ink_curve(v - 1));
    }
}

fn mean_level(d: &mut Diffuser, value: u8, w: usize, h: usize) -> f64 {
    let line = vec![value; w];
    let mut sum = 0u64;
    for _ in 0..h {
        d.process(&line);
        sum += d.output().iter().map(|&q| q as u64).sum::<u64>();
    }
    sum as f64 / (w * h) as f64
}

#[test]
fn diffuser_extremes() {
    let mut d = Diffuser::new(64, 2);
    assert_eq!(mean_level(&mut d, 0, 64, 20), 0.0);
    d.reset();
    assert_eq!(mean_level(&mut d, 255, 64, 20), 1.0);
}

#[test]
fn diffuser_preserves_density_two_levels() {
    let mut d = Diffuser::new(200, 2);
    let mean = mean_level(&mut d, 64, 200, 200);
    assert!((mean - 64.0 / 255.0).abs() < 0.01, "mean = {mean}");
}

#[test]
fn diffuser_preserves_density_four_levels() {
    let mut d = Diffuser::new(200, 4);
    let mean = mean_level(&mut d, 128, 200, 200) / 3.0;
    assert!((mean - 128.0 / 255.0).abs() < 0.01, "mean = {mean}");
}

#[test]
fn pipeline_white_and_black_rgb() {
    let w = 32;
    let mut p = SimplePipeline::new(w, InputFormat::Rgb8, 2);
    let white = vec![255u8; w * 3];
    let line = p.process_line(&white);
    for plane in [line.c, line.m, line.y, line.k] {
        assert!(plane.iter().all(|&q| q == 0));
    }
    let black = vec![0u8; w * 3];
    let line = p.process_line(&black);
    assert!(line.k.iter().all(|&q| q == 1));
    for plane in [line.c, line.m, line.y] {
        assert!(plane.iter().all(|&q| q == 0));
    }
}

#[test]
fn pipeline_cyan_only_uses_cyan() {
    let w = 16;
    let mut p = SimplePipeline::new(w, InputFormat::Rgb8, 2);
    let cyan: Vec<u8> = (0..w).flat_map(|_| [0u8, 255, 255]).collect();
    let line = p.process_line(&cyan);
    assert!(line.c.iter().all(|&q| q == 1));
    for plane in [line.m, line.y, line.k] {
        assert!(plane.iter().all(|&q| q == 0));
    }
}

#[test]
fn pipeline_gray_uses_only_k_with_expected_density() {
    let (w, h) = (200, 200);
    let mut p = SimplePipeline::new(w, InputFormat::Gray8, 2);
    let gray = vec![128u8; w];
    let mut k_sum = 0u64;
    for _ in 0..h {
        let line = p.process_line(&gray);
        for plane in [line.c, line.m, line.y] {
            assert!(plane.iter().all(|&q| q == 0));
        }
        k_sum += line.k.iter().map(|&q| q as u64).sum::<u64>();
    }
    let mean = k_sum as f64 / (w * h) as f64;
    let expected = ink_curve(127) as f64 / 255.0;
    assert!(
        (mean - expected).abs() < 0.01,
        "mean = {mean}, expected = {expected}"
    );
}

#[test]
#[should_panic]
fn pipeline_rejects_wrong_line_length() {
    let mut p = SimplePipeline::new(10, InputFormat::Rgb8, 2);
    p.process_line(&[0u8; 10]);
}

#[test]
fn diffuser_non_divisor_levels_saturate_without_error_buildup() {
    // levels = 8 → max_q = 7 does not divide 4080
    let w = 300;
    let mut d = Diffuser::new(w, 8);
    let full = vec![255u8; w];
    for _ in 0..100 {
        d.process(&full);
        assert!(d.output().iter().all(|&q| q == 7));
    }
    // After a saturated area, white must stay white (no bled error).
    let white = vec![0u8; w];
    for _ in 0..3 {
        d.process(&white);
        assert!(d.output().iter().all(|&q| q == 0));
    }
}
