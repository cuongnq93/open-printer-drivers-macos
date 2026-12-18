use dcpt700w_protocol::*;

#[test]
fn paper_geometry() {
    assert_eq!(
        (
            Paper::A4.width(),
            Paper::A4.height_lines(),
            Paper::A4.rows()
        ),
        (4808, 6868, 3434)
    );
    assert_eq!(
        (
            Paper::Letter.width(),
            Paper::Letter.height_lines(),
            Paper::Letter.rows()
        ),
        (4952, 6452, 3226)
    );
}

#[test]
fn page_headers_match_protocol() {
    // docs/protocol.md §3, verbatim
    let a4_color: [u8; 50] = [
        0x52, 0x02, 0x01, 0x49, 0x41, 0x4D, 0x08, 0x44, 0x00, 0x4E, 0x04, 0x00, 0x4E, 0x05, 0x00,
        0x50, 0x80, 0x00, 0xD1, 0x54, 0x03, 0x73, 0x01, 0x53, 0x4A, 0x00, 0x49, 0x00, 0x49, 0x00,
        0x49, 0x00, 0x79, 0x00, 0x55, 0x53, 0x04, 0x00, 0x02, 0x01, 0x00, 0x51, 0x59, 0x00, 0x00,
        0x58, 0x00, 0x00, 0x49, 0x41,
    ];
    let letter_mono: [u8; 50] = [
        0x52, 0x02, 0x01, 0x49, 0x40, 0x4D, 0x08, 0x44, 0x00, 0x4E, 0x04, 0x00, 0x4E, 0x05, 0x00,
        0x50, 0x80, 0x01, 0xD1, 0x54, 0x03, 0x73, 0x00, 0x53, 0x4A, 0x00, 0x4B, 0x00, 0x4A, 0x00,
        0x4B, 0x00, 0x79, 0x00, 0x55, 0x53, 0x04, 0x00, 0x02, 0x01, 0x00, 0x51, 0x59, 0x00, 0x00,
        0x58, 0x00, 0x00, 0x49, 0x40,
    ];
    assert_eq!(page_header(Paper::A4, Mode::Color), &a4_color);
    assert_eq!(page_header(Paper::Letter, Mode::Mono), &letter_mono);
    let a4_mono = page_header(Paper::A4, Mode::Mono);
    let diff: Vec<usize> = (0..50).filter(|&i| a4_mono[i] != a4_color[i]).collect();
    assert_eq!(diff, vec![4, 17, 49]);
    let letter_color = page_header(Paper::Letter, Mode::Color);
    let diff: Vec<usize> = (0..50)
        .filter(|&i| letter_color[i] != a4_color[i])
        .collect();
    assert_eq!(diff, vec![22, 26, 28, 30]);
}

#[test]
fn pack_and_unpack() {
    let mut packed = Vec::new();
    pack_row(&[1, 2, 3, 4, 0, 4], &mut packed);
    assert_eq!(packed, vec![0x12, 0x34, 0x04]);
    let mut levels = Vec::new();
    unpack_row(&packed, &mut levels);
    assert_eq!(levels, vec![1, 2, 3, 4, 0, 4]);
}

fn compressed(row: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    compress_row(row, &mut out);
    out
}

#[test]
fn compress_protocol_examples() {
    // docs/protocol.md §8: dot-A4-Mono, byte 50 = 0x30
    let mut row = vec![0u8; 2404];
    row[50] = 0x30;
    let mut expected = vec![0x1F, 0x33, 0x30];
    expected.extend([0x1F; 75]);
    expected.push(0x1C);
    assert_eq!(compressed(&row), expected);
    // 31 zero bytes then a literal: 1F 20 xx (not 3F xx)
    let mut row = vec![0u8; 31];
    row.push(0x10);
    assert_eq!(compressed(&row), vec![0x1F, 0x20, 0x10]);
    // trailing zero bytes of a row are a multiple of 31: no extra byte is emitted
    let mut row = vec![0x05];
    row.extend([0u8; 62]);
    assert_eq!(compressed(&row), vec![0x20, 0x05, 0x1F, 0x1F]);
    // literal of at most 7 bytes per block
    assert_eq!(
        compressed(&[1u8; 10]),
        vec![0xE0, 1, 1, 1, 1, 1, 1, 1, 0x60, 1, 1, 1]
    );
    assert_eq!(compressed(&[]), Vec::<u8>::new());
}

#[test]
fn compress_round_trip() {
    let mut seed = 12345u32;
    for _ in 0..200 {
        let row: Vec<u8> = (0..2404)
            .map(|_| {
                seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                let v = (seed >> 16) as u8;
                if v < 180 {
                    0
                } else {
                    v
                }
            })
            .collect();
        let mut out = Vec::new();
        decompress(&compressed(&row), &mut out).unwrap();
        assert_eq!(out, row);
    }
}

#[test]
fn decompress_truncated() {
    let mut out = Vec::new();
    assert!(matches!(
        decompress(&[0x40, 0x01], &mut out),
        Err(DecodeError::Truncated { .. })
    ));
}

fn feed(lines: u32) -> Vec<u8> {
    let mut out = Vec::new();
    write_feed(&mut out, lines);
    out
}

#[test]
fn feed_protocol_examples() {
    assert_eq!(feed(12), vec![b'F', 0xE0, 0x01]);
    assert_eq!(feed(392), vec![b'F', 0x40, 0x3D]);
    assert_eq!(feed(8), vec![b'F', 0x40, 0x01]);
    assert_eq!(feed(618), vec![b'F', 0x90, 0x60]);
    let mut expected = Vec::new();
    for _ in 0..8 {
        expected.extend([b'F', 0xFF, 0x7F]);
    }
    expected.extend([b'F', 0x78, 0x72]);
    assert_eq!(feed(7286), expected);
}

#[test]
#[should_panic(expected = "paper feed of 0 lines")]
fn feed_zero_panics() {
    feed(0);
}
