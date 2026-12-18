use mkpage::{pixel, write_ppm, Pattern, DOT};

#[test]
fn ppm_header_and_size() {
    let mut buf = Vec::new();
    write_ppm(&mut buf, Pattern::White, 3, 2).unwrap();
    let header = b"P6\n3 2\n255\n";
    assert_eq!(&buf[..header.len()], header);
    assert_eq!(buf.len(), header.len() + 3 * 2 * 3);
    assert!(buf[header.len()..].iter().all(|&b| b == 255));
}

#[test]
fn gray_ramp_endpoints() {
    assert_eq!(pixel(Pattern::GrayRamp, 0, 0, 256), [255, 255, 255]);
    assert_eq!(pixel(Pattern::GrayRamp, 255, 0, 256), [0, 0, 0]);
}

#[test]
fn dot_has_exactly_one_black_pixel() {
    let (w, h) = (300u32, 300u32);
    let mut black = 0;
    for y in 0..h {
        for x in 0..w {
            if pixel(Pattern::Dot, x, y, w) == [0, 0, 0] {
                black += 1;
                assert_eq!((x, y), DOT);
            }
        }
    }
    assert_eq!(black, 1);
}

#[test]
fn names_round_trip() {
    for p in Pattern::ALL {
        assert_eq!(Pattern::from_name(p.name()), Some(p));
        assert!(!p.name().contains('-'), "pattern name must not contain '-'");
    }
    assert_eq!(Pattern::from_name("nope"), None);
}
