use halftone::color::{InkConfig, InkCurve};
use halftone::dither::Diffuser;
use halftone::{ColorPipeline, InputFormat, SimplePipeline};

/// DCP-T700W parameters, used as the test configuration.
const INK: InkConfig = InkConfig {
    gamma: 1.4,
    limit: 242,
    gcr: 1.0,
};
const INK_LIMIT: u8 = INK.limit;

fn curve() -> InkCurve {
    InkCurve::new(INK)
}

#[test]
fn color_conversion_primaries() {
    assert_eq!(curve().rgb_to_cmyk(255, 255, 255), [0, 0, 0, 0]);
    assert_eq!(curve().rgb_to_cmyk(0, 0, 0), [0, 0, 0, INK_LIMIT]);
    assert_eq!(curve().rgb_to_cmyk(0, 255, 255), [INK_LIMIT, 0, 0, 0]);
    assert_eq!(curve().rgb_to_cmyk(255, 0, 255), [0, INK_LIMIT, 0, 0]);
    assert_eq!(curve().rgb_to_cmyk(255, 255, 0), [0, 0, INK_LIMIT, 0]);
    // Neutral grey uses only K
    let [c, m, y, k] = curve().rgb_to_cmyk(128, 128, 128);
    assert_eq!((c, m, y), (0, 0, 0));
    assert_eq!(k, curve().apply(127));
}

#[test]
fn ink_curve_endpoints_and_monotonic() {
    assert_eq!(curve().apply(0), 0);
    assert_eq!(curve().apply(255), INK_LIMIT);
    for v in 1..=255u8 {
        assert!(curve().apply(v) >= curve().apply(v - 1));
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
    for levels in [2u8, 5] {
        let mut d = Diffuser::new(64, levels);
        assert_eq!(mean_level(&mut d, 0, 64, 20), 0.0);
        d.reset();
        assert_eq!(mean_level(&mut d, 255, 64, 20), (levels - 1) as f64);
    }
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
fn diffuser_preserves_density_five_levels() {
    for v in [16u8, 64, 128, 200, 242, 250] {
        let mut d = Diffuser::new(200, 5);
        let mean = mean_level(&mut d, v, 200, 200) / 4.0;
        assert!(
            (mean - v as f64 / 255.0).abs() < 0.01,
            "v = {v}, mean = {mean}"
        );
    }
}

#[test]
fn diffuser_non_divisor_levels_saturate_without_error_buildup() {
    // levels = 8 -> max_q = 7 does not divide 4080 evenly
    let w = 300;
    let mut d = Diffuser::new(w, 8);
    let full = vec![255u8; w];
    for _ in 0..100 {
        d.process(&full);
        assert!(d.output().iter().all(|&q| q == 7));
    }
    let white = vec![0u8; w];
    for _ in 0..3 {
        d.process(&white);
        assert!(d.output().iter().all(|&q| q == 0));
    }
}

#[test]
fn pipeline_white_rgb_has_no_ink() {
    let w = 32;
    let mut p = SimplePipeline::new(w, InputFormat::Rgb8, 5, INK);
    let white = vec![255u8; w * 3];
    for _ in 0..5 {
        let line = p.process_line(&white);
        for plane in [line.c, line.m, line.y, line.k] {
            assert!(plane.iter().all(|&q| q == 0));
        }
    }
}

/// Solid plane at 5 levels: every pixel is level 3 or 4, average density ~ INK_LIMIT/255.
fn assert_solid(levels: &[u8], sum: &mut u64) {
    assert!(levels.iter().all(|&q| q == 3 || q == 4), "{levels:?}");
    *sum += levels.iter().map(|&q| q as u64).sum::<u64>();
}

#[test]
fn pipeline_black_rgb_uses_k_with_ink_limit() {
    let (w, h) = (64, 50);
    let mut p = SimplePipeline::new(w, InputFormat::Rgb8, 5, INK);
    let black = vec![0u8; w * 3];
    let mut sum = 0;
    for _ in 0..h {
        let line = p.process_line(&black);
        assert_solid(line.k, &mut sum);
        for plane in [line.c, line.m, line.y] {
            assert!(plane.iter().all(|&q| q == 0));
        }
    }
    let mean = sum as f64 / (w * h * 4) as f64;
    assert!(
        (mean - INK_LIMIT as f64 / 255.0).abs() < 0.01,
        "mean = {mean}"
    );
}

#[test]
fn pipeline_cyan_only_uses_cyan() {
    let w = 64;
    let mut p = SimplePipeline::new(w, InputFormat::Rgb8, 5, INK);
    let cyan: Vec<u8> = (0..w).flat_map(|_| [0u8, 255, 255]).collect();
    let mut sum = 0;
    for _ in 0..20 {
        let line = p.process_line(&cyan);
        assert_solid(line.c, &mut sum);
        for plane in [line.m, line.y, line.k] {
            assert!(plane.iter().all(|&q| q == 0));
        }
    }
}

#[test]
fn pipeline_gray_uses_only_k_with_expected_density() {
    let (w, h) = (200, 200);
    let mut p = SimplePipeline::new(w, InputFormat::Gray8, 5, INK);
    let gray = vec![128u8; w];
    let mut k_sum = 0u64;
    for _ in 0..h {
        let line = p.process_line(&gray);
        for plane in [line.c, line.m, line.y] {
            assert!(plane.iter().all(|&q| q == 0));
        }
        k_sum += line.k.iter().map(|&q| q as u64).sum::<u64>();
    }
    let mean = k_sum as f64 / (w * h * 4) as f64;
    let expected = curve().apply(127) as f64 / 255.0;
    assert!(
        (mean - expected).abs() < 0.01,
        "mean = {mean}, expected = {expected}"
    );
}

#[test]
fn reset_page_clears_diffusion_state() {
    let w = 64;
    let gray = vec![100u8; w];
    let mut fresh = SimplePipeline::new(w, InputFormat::Gray8, 5, INK);
    let expected = fresh.process_line(&gray).k.to_vec();
    let mut used = SimplePipeline::new(w, InputFormat::Gray8, 5, INK);
    for _ in 0..20 {
        used.process_line(&gray);
    }
    used.reset_page();
    assert_eq!(used.process_line(&gray).k, &expected[..]);
}

#[test]
#[should_panic(expected = "wrong RGB line length")]
fn pipeline_rejects_wrong_rgb_line_length() {
    let mut p = SimplePipeline::new(10, InputFormat::Rgb8, 5, INK);
    p.process_line(&[0u8; 10]);
}

#[test]
#[should_panic(expected = "wrong Gray line length")]
fn pipeline_rejects_wrong_gray_line_length() {
    let mut p = SimplePipeline::new(10, InputFormat::Gray8, 5, INK);
    p.process_line(&[0u8; 30]);
}

#[test]
fn ink_curve_follows_config() {
    let lighter = InkCurve::new(InkConfig {
        gamma: 1.0,
        limit: 100,
        gcr: 1.0,
    });
    assert_eq!(lighter.apply(255), 100);
    assert_eq!(lighter.apply(0), 0);
    assert_eq!(curve().apply(255), 242);
    // gcr = 0: the common grey is not replaced by K
    let no_gcr = InkCurve::new(InkConfig { gcr: 0.0, ..INK });
    let [c, m, y, k] = no_gcr.rgb_to_cmyk(0, 0, 0);
    assert_eq!((c, m, y, k), (242, 242, 242, 0));
}

#[test]
#[should_panic(expected = "gcr must be in 0..=1")]
fn ink_curve_rejects_out_of_range_gcr() {
    InkCurve::new(InkConfig { gcr: 1.5, ..INK });
}
