use dcpt700w_protocol::consts::*;
use dcpt700w_protocol::*;

fn f(units: u16) -> [u8; 3] {
    [b'F', units as u8, (units >> 8) as u8]
}

/// `white-A4-Color.prn` per docs/protocol.md §9.3 (4829 bytes).
fn white_a4_color() -> Vec<u8> {
    let mut v = vec![0u8; PAD_LEN];
    v.extend(JOB_START);
    v.extend(PAGE_START);
    v.extend(page_header(Paper::A4, Mode::Color));
    v.extend(f(480));
    for _ in 0..17 {
        v.extend(f(15680));
        v.extend(f(320));
        v.extend(f(320));
    }
    v.push(PAGE_END);
    v.extend(JOB_END);
    v
}

/// `dot-A4-Mono.prn` per docs/protocol.md §5, §6.5, §8, §11 (5033 bytes).
fn dot_a4_mono() -> Vec<u8> {
    let mut v = vec![0u8; PAD_LEN];
    v.extend(JOB_START);
    v.extend(PAGE_START);
    v.extend(page_header(Paper::A4, Mode::Mono));
    v.extend([b'F', 0x90, 0x60]);
    v.extend(PASS_INIT);
    for (level, count) in [(0u8, 1_004_871u32), (1, 0), (2, 0), (3, 1), (4, 0)] {
        v.extend([b'g', 0, level]);
        v.extend(count.to_le_bytes());
    }
    v.extend([b'G', 0x4F, 0x00, 0x1F, 0x33, 0x30]);
    v.extend([0x1F; 75]);
    v.push(0x1C);
    v.extend([b'Z'; 208]);
    for _ in 0..8 {
        v.extend([b'F', 0xFF, 0x7F]);
    }
    v.extend([b'F', 0xE8, 0x11]);
    v.push(PAGE_END);
    v.extend(JOB_END);
    v
}

#[test]
fn decodes_white_a4_color() {
    let data = white_a4_color();
    assert_eq!(data.len(), 4829);
    let job = decode(&data).unwrap();
    assert_eq!(job.pages.len(), 1);
    let p = &job.pages[0];
    assert_eq!((p.paper, p.mode), (Paper::A4, Mode::Color));
    assert!(p.passes.is_empty());
    assert_eq!(p.feeds.len(), 52);
    assert_eq!(p.feeds.iter().map(|&u| u as u64).sum::<u64>(), 40 * 6948);
    assert!(p
        .planes
        .iter()
        .all(|pl| pl.len() == 3434 && pl.iter().all(Option::is_none)));
}

#[test]
fn decodes_dot_a4_mono() {
    let data = dot_a4_mono();
    assert_eq!(data.len(), 5033);
    let job = decode(&data).unwrap();
    let p = &job.pages[0];
    assert_eq!((p.paper, p.mode), (Paper::A4, Mode::Mono));
    assert_eq!(
        p.passes,
        vec![PassInfo {
            f: 618,
            d: None,
            data_rows: 1
        }]
    );
    let row = p.planes[3][100].as_ref().expect("row y=200 has ink");
    assert_eq!(row.len(), 2404);
    assert_eq!(row[50], 0x30);
    assert_eq!(row.iter().filter(|&&b| b != 0).count(), 1);
    let inked: usize = p
        .planes
        .iter()
        .map(|pl| pl.iter().filter(|r| r.is_some()).count())
        .sum();
    assert_eq!(inked, 1);
    assert!(p.d_offsets.is_empty());
}

#[test]
fn decodes_two_pages() {
    let one = white_a4_color();
    let mut two = one[..one.len() - 2].to_vec();
    two.extend(&one[PAD_LEN + JOB_START.len()..]);
    let job = decode(&two).unwrap();
    assert_eq!(job.pages.len(), 2);
}

#[test]
fn records_d_offsets_in_color_pass() {
    // The first slot A pass (f = 404) has only one K row: r = 108 (y = 200), q = 3.
    let mut v = vec![0u8; PAD_LEN];
    v.extend(JOB_START);
    v.extend(PAGE_START);
    v.extend(page_header(Paper::A4, Mode::Color));
    v.extend(f(480));
    v.extend(f(15680));
    let d_at = v.len() + 1;
    v.extend([b'D', 0xFF]);
    v.extend(PASS_INIT);
    for id in [2u8, 3, 1, 0] {
        for level in 0..5u8 {
            v.extend([b'g', id, level, 0, 0, 0, 0]);
        }
    }
    for k in 0..840 {
        if k == 108 * 4 + 3 {
            v.extend([b'G', 0x4F, 0x00, 0x1F, 0x33, 0x30]);
            v.extend([0x1F; 75]);
            v.push(0x1C);
        } else {
            v.push(b'Z');
        }
    }
    v.push(PAGE_END);
    v.extend(JOB_END);
    let job = decode(&v).unwrap();
    let p = &job.pages[0];
    assert_eq!(p.d_offsets, vec![d_at]);
    assert_eq!(
        p.passes,
        vec![PassInfo {
            f: 404,
            d: Some(0xFF),
            data_rows: 1
        }]
    );
    assert!(p.planes[3][100].is_some());
}

#[test]
fn rejects_bad_input() {
    let mut data = white_a4_color();
    data[10] = 1;
    assert!(matches!(
        decode(&data),
        Err(DecodeError::Unexpected { offset: 10, .. })
    ));

    let mut data = white_a4_color();
    data[PAD_LEN + 7 + 5] = 0x00; // corrupt the first byte of PAGE_HDR
    assert!(matches!(
        decode(&data),
        Err(DecodeError::UnknownHeader { .. })
    ));

    let data = white_a4_color();
    assert!(decode(&data[..data.len() - 1]).is_err());

    let mut data = dot_a4_mono();
    let g = data
        .windows(3)
        .position(|w| w == [b'G', 0x4F, 0x00])
        .unwrap();
    data[g + 1] = 0x4E; // len 78 instead of 79 -> decompression is short by 0x1C (28 bytes)
    assert!(decode(&data).is_err());
}
