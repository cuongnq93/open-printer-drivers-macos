use dcpt700w_protocol::consts::*;
use dcpt700w_protocol::*;

fn job(pages: &[PageBuffer]) -> Vec<u8> {
    let mut w = JobWriter::new(Vec::new());
    for p in pages {
        w.write_page(p).unwrap();
    }
    w.finish().unwrap()
}

fn page_with(
    paper: Paper,
    mode: Mode,
    mut row: impl FnMut(usize, &mut [Vec<u8>; 4]),
) -> PageBuffer {
    let mut p = PageBuffer::new(paper, mode);
    let mut planes: [Vec<u8>; 4] = std::array::from_fn(|_| vec![0u8; paper.width()]);
    for j in 0..paper.rows() {
        for pl in planes.iter_mut() {
            pl.fill(0);
        }
        row(j, &mut planes);
        p.push_row([&planes[0], &planes[1], &planes[2], &planes[3]])
            .unwrap();
    }
    p
}

fn blank(paper: Paper, mode: Mode) -> PageBuffer {
    page_with(paper, mode, |_, _| {})
}

#[test]
fn white_pages_have_reference_sizes() {
    // size of drivers/brother-dcpt700w/golden/out/white-*.prn
    assert_eq!(job(&[blank(Paper::A4, Mode::Color)]).len(), 4829);
    assert_eq!(job(&[blank(Paper::Letter, Mode::Color)]).len(), 4820);
    assert_eq!(job(&[blank(Paper::A4, Mode::Mono)]).len(), 4700);
    assert_eq!(job(&[blank(Paper::Letter, Mode::Mono)]).len(), 4700);
}

#[test]
fn white_a4_color_feed_schedule() {
    let f = |u: u16| [b'F', u as u8, (u >> 8) as u8];
    let mut expected = vec![0u8; PAD_LEN];
    expected.extend(JOB_START);
    expected.extend(PAGE_START);
    expected.extend(page_header(Paper::A4, Mode::Color));
    expected.extend(f(480));
    for _ in 0..17 {
        expected.extend(f(15680));
        expected.extend(f(320));
        expected.extend(f(320));
    }
    expected.push(PAGE_END);
    expected.extend(JOB_END);
    assert_eq!(job(&[blank(Paper::A4, Mode::Color)]), expected);
}

fn dot(paper: Paper, mode: Mode) -> PageBuffer {
    page_with(paper, mode, |j, pl| {
        if j == 100 {
            pl[3][100] = 3;
        }
    })
}

#[test]
fn dot_a4_mono_matches_protocol_example() {
    let bytes = job(&[dot(Paper::A4, Mode::Mono)]);
    assert_eq!(bytes.len(), 5033);
    let mut exp = vec![b'F', 0x90, 0x60];
    exp.extend(PASS_INIT);
    for (level, count) in [(0u8, 1_004_871u32), (1, 0), (2, 0), (3, 1), (4, 0)] {
        exp.extend([b'g', 0, level]);
        exp.extend(count.to_le_bytes());
    }
    exp.extend([b'G', 0x4F, 0x00, 0x1F, 0x33, 0x30]);
    exp.extend([0x1F; 75]);
    exp.push(0x1C);
    exp.extend([b'Z'; 208]);
    for _ in 0..8 {
        exp.extend([b'F', 0xFF, 0x7F]);
    }
    exp.extend([b'F', 0xE8, 0x11]);
    exp.push(PAGE_END);
    exp.extend(JOB_END);
    assert_eq!(&bytes[PAD_LEN + 7 + 5 + 50..], &exp[..]);
}

#[test]
fn dot_a4_color_single_pass() {
    // drivers/brother-dcpt700w/golden/out/dot-A4-Color.prn is 5897 bytes long, one slot A pass at f = 404.
    let bytes = job(&[dot(Paper::A4, Mode::Color)]);
    assert_eq!(bytes.len(), 5897);
    let decoded = decode(&bytes).unwrap();
    assert_eq!(
        decoded.pages[0].passes,
        vec![PassInfo {
            f: 404,
            d: Some(0),
            data_rows: 1
        }]
    );
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
}

fn random_page(paper: Paper, mode: Mode, seed: u64) -> (PageBuffer, Vec<[Vec<u8>; 4]>) {
    let mut rng = Lcg(seed);
    let mut rows = Vec::new();
    let p = page_with(paper, mode, |_, pl| {
        for plane in pl.iter_mut() {
            if rng.next().is_multiple_of(4) {
                let start = (rng.next() as usize) % paper.width();
                let len = (rng.next() as usize) % 300;
                for cell in &mut plane[start..(start + len).min(paper.width())] {
                    *cell = (rng.next() % 5) as u8;
                }
            }
        }
        rows.push(pl.clone());
    });
    (p, rows)
}

fn assert_round_trip(paper: Paper, mode: Mode, seed: u64) {
    let (page, rows) = random_page(paper, mode, seed);
    let decoded = decode(&job(&[page])).unwrap();
    let dp = &decoded.pages[0];
    assert_eq!((dp.paper, dp.mode), (paper, mode));
    let mut packed = Vec::new();
    for (j, row) in rows.iter().enumerate() {
        for (q, levels) in row.iter().enumerate() {
            let used = mode == Mode::Color || q == 3;
            let expected = if used && levels.iter().any(|&l| l != 0) {
                pack_row(levels, &mut packed);
                Some(packed.clone())
            } else {
                None
            };
            assert_eq!(dp.planes[q][j], expected, "row {j} plane {q}");
        }
    }
}

#[test]
fn round_trip_color_a4() {
    assert_round_trip(Paper::A4, Mode::Color, 1);
}

#[test]
fn round_trip_mono_letter() {
    assert_round_trip(Paper::Letter, Mode::Mono, 2);
}

#[test]
fn mono_ignores_cmy_planes() {
    let cyan_only = page_with(Paper::A4, Mode::Mono, |_, pl| pl[0].fill(4));
    assert_eq!(job(&[cyan_only]), job(&[blank(Paper::A4, Mode::Mono)]));
}

#[test]
fn rejects_bad_rows() {
    let mut p = PageBuffer::new(Paper::A4, Mode::Color);
    let ok = vec![0u8; 4808];
    let short = vec![0u8; 10];
    assert_eq!(
        p.push_row([&ok, &ok, &short, &ok]),
        Err(EncodeError::RowLength {
            expected: 4808,
            got: 10
        })
    );
    let mut bad = vec![0u8; 4808];
    bad[7] = 5;
    assert_eq!(
        p.push_row([&ok, &bad, &ok, &ok]),
        Err(EncodeError::Level { x: 7, level: 5 })
    );
    assert_eq!(p.rows_pushed(), 0);
    let mut full = blank(Paper::A4, Mode::Mono);
    assert_eq!(
        full.push_row([&ok, &ok, &ok, &ok]),
        Err(EncodeError::TooManyRows { max: 3434 })
    );
}

#[test]
fn multi_page_job_has_single_pad() {
    let bytes = job(&[blank(Paper::A4, Mode::Color), dot(Paper::A4, Mode::Color)]);
    assert_eq!(bytes.len(), 4829 - 2 + (5897 - PAD_LEN - JOB_START.len()));
    assert_eq!(decode(&bytes).unwrap().pages.len(), 2);
}

#[test]
fn finish_without_pages_writes_nothing() {
    let w = JobWriter::new(Vec::new());
    assert!(!w.has_started());
    assert!(w.finish().unwrap().is_empty());
}
