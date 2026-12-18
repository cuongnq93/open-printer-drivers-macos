use cups_raster::{Endian, PageHeader, CSPACE_RGB, CSPACE_SW};
use dcpt700w_protocol::{decode, unpack_row, DecodedPage, Mode, Paper};
use rastertobrt700w::{run, FilterError, Outcome};
use std::sync::atomic::AtomicBool;

const A4: [u32; 2] = [595, 842];
const LETTER: [u32; 2] = [612, 792];
const RES: [u32; 2] = [600, 300];

/// A complete little-endian v3 raster page (origin at the top-left corner).
fn page(
    size: [u32; 2],
    res: [u32; 2],
    color: bool,
    height: Option<u32>,
    pixel: impl Fn(u32, u32) -> [u8; 3],
) -> Vec<u8> {
    let width = size[0] * res[0] / 72;
    let height = height.unwrap_or(size[1] * res[1] / 72);
    page_raw(size, res, color, [width, height], [0; 4], pixel)
}

/// A raster page with arbitrary pixel dimensions and `imaging_bbox`.
fn page_raw(
    size: [u32; 2],
    res: [u32; 2],
    color: bool,
    [width, height]: [u32; 2],
    imaging_bbox: [u32; 4],
    pixel: impl Fn(u32, u32) -> [u8; 3],
) -> Vec<u8> {
    let (bpp, cs) = if color {
        (24, CSPACE_RGB)
    } else {
        (8, CSPACE_SW)
    };
    let h = PageHeader {
        hw_resolution: res,
        page_size: size,
        width,
        height,
        bits_per_color: 8,
        bits_per_pixel: bpp,
        bytes_per_line: width * bpp / 8,
        color_order: 0,
        color_space: cs,
        imaging_bbox,
        ..Default::default()
    };
    let mut v = h.to_bytes(Endian::Little);
    for y in 0..height {
        for x in 0..width {
            let px = pixel(x, y);
            if color {
                v.extend(px);
            } else {
                v.push(px[0]);
            }
        }
    }
    v
}

fn stream(pages: &[Vec<u8>]) -> Vec<u8> {
    let mut s = b"3SaR".to_vec();
    for p in pages {
        s.extend(p);
    }
    s
}

fn run_with(data: &[u8], cancelled: bool) -> (Result<Outcome, FilterError>, Vec<u8>) {
    let cancel = AtomicBool::new(cancelled);
    let mut out = Vec::new();
    let mut log = Vec::new();
    let r = run(data, &mut out, &cancel, &mut log);
    (r, out)
}

fn inked_rows(p: &DecodedPage, q: usize) -> Vec<usize> {
    (0..p.paper.rows())
        .filter(|&j| p.planes[q][j].is_some())
        .collect()
}

const WHITE: [u8; 3] = [255, 255, 255];

#[test]
fn white_a4_color_has_reference_size() {
    let data = stream(&[page(A4, RES, true, None, |_, _| WHITE)]);
    let (r, out) = run_with(&data, false);
    assert_eq!(r.unwrap(), Outcome::Completed { pages: 1 });
    assert_eq!(out.len(), 4829);
    let job = decode(&out).unwrap();
    assert_eq!(
        (job.pages[0].paper, job.pages[0].mode),
        (Paper::A4, Mode::Color)
    );
    assert!(job.pages[0].passes.is_empty());
}

#[test]
fn white_letter_mono_has_reference_size() {
    let data = stream(&[page(LETTER, RES, false, None, |_, _| WHITE)]);
    let (r, out) = run_with(&data, false);
    assert_eq!(r.unwrap(), Outcome::Completed { pages: 1 });
    assert_eq!(out.len(), 4700);
    let p = &decode(&out).unwrap().pages[0];
    assert_eq!((p.paper, p.mode), (Paper::Letter, Mode::Mono));
}

#[test]
fn black_rect_lands_in_cropped_coordinates() {
    // Raster coordinates = printable-area coordinates + margin (75 px, 37 rows).
    let data = stream(&[page(A4, RES, false, None, |x, y| {
        if (675..1275).contains(&x) && (637..937).contains(&y) {
            [0; 3]
        } else {
            WHITE
        }
    })]);
    let (r, out) = run_with(&data, false);
    r.unwrap();
    let p = &decode(&out).unwrap().pages[0];
    assert_eq!(inked_rows(p, 3), (600..900).collect::<Vec<_>>());
    let mut levels = Vec::new();
    let (mut min_x, mut max_x) = (usize::MAX, 0);
    for row in p.planes[3].iter().flatten() {
        unpack_row(row, &mut levels);
        for (x, &l) in levels.iter().enumerate() {
            if l != 0 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
            }
        }
    }
    assert_eq!((min_x, max_x), (600, 1199));
}

#[test]
fn imageable_area_raster_is_not_cropped() {
    // macOS sends only the printable area: the raster origin is already (9 pt, 9 pt), so no further cropping.
    let data = stream(&[page_raw(
        A4,
        RES,
        false,
        [4808, 3433],
        [9, 9, 586, 833],
        |x, y| {
            if (600..1200).contains(&x) && (600..900).contains(&y) {
                [0; 3]
            } else {
                WHITE
            }
        },
    )]);
    let (r, out) = run_with(&data, false);
    r.unwrap();
    let p = &decode(&out).unwrap().pages[0];
    assert_eq!(inked_rows(p, 3), (600..900).collect::<Vec<_>>());
    let mut levels = Vec::new();
    let (mut min_x, mut max_x) = (usize::MAX, 0);
    for row in p.planes[3].iter().flatten() {
        unpack_row(row, &mut levels);
        for (x, &l) in levels.iter().enumerate() {
            if l != 0 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
            }
        }
    }
    assert_eq!((min_x, max_x), (600, 1199));
}

#[test]
fn cyan_a4_color_fills_only_c_plane() {
    let data = stream(&[page(A4, RES, true, None, |_, _| [0, 255, 255])]);
    let (r, out) = run_with(&data, false);
    r.unwrap();
    let p = &decode(&out).unwrap().pages[0];
    assert_eq!(inked_rows(p, 0).len(), 3434);
    for q in 1..4 {
        assert!(inked_rows(p, q).is_empty(), "plane {q}");
    }
}

#[test]
fn short_raster_is_padded_white() {
    let data = stream(&[page(A4, RES, false, Some(100), |_, _| [0; 3])]);
    let (r, out) = run_with(&data, false);
    r.unwrap();
    let p = &decode(&out).unwrap().pages[0];
    assert_eq!(inked_rows(p, 3), (0..63).collect::<Vec<_>>());
}

#[test]
fn two_pages() {
    let white = page(A4, RES, false, Some(40), |_, _| WHITE);
    let data = stream(&[white.clone(), white]);
    let (r, out) = run_with(&data, false);
    assert_eq!(r.unwrap(), Outcome::Completed { pages: 2 });
    assert_eq!(decode(&out).unwrap().pages.len(), 2);
}

#[test]
fn rejects_wrong_resolution() {
    let data = stream(&[page(A4, [600, 600], false, Some(10), |_, _| WHITE)]);
    assert!(matches!(
        run_with(&data, false).0,
        Err(FilterError::Setup(_))
    ));
}

#[test]
fn rejects_unknown_paper() {
    let data = stream(&[page([500, 700], RES, false, Some(10), |_, _| WHITE)]);
    assert!(matches!(
        run_with(&data, false).0,
        Err(FilterError::Setup(_))
    ));
}

#[test]
fn cancel_before_start_outputs_nothing() {
    let data = stream(&[page(A4, RES, false, Some(10), |_, _| WHITE)]);
    let (r, out) = run_with(&data, true);
    assert_eq!(r.unwrap(), Outcome::Cancelled { pages: 0 });
    assert!(out.is_empty());
}

/// A complete page followed by a second page truncated mid-data.
fn truncated_second_page() -> Vec<u8> {
    let ok = page(A4, RES, false, Some(40), |_, _| WHITE);
    let bad = page(A4, RES, false, None, |_, _| WHITE);
    let mut data = stream(&[ok]);
    data.extend(&bad[..bad.len().min(1796 + 5000)]);
    data
}

struct CancelAtEof<'a> {
    data: &'a [u8],
    cancel: &'a AtomicBool,
}

impl std::io::Read for CancelAtEof<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.data.len().min(buf.len());
        buf[..n].copy_from_slice(&self.data[..n]);
        self.data = &self.data[n..];
        if n == 0 {
            self.cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(n)
    }
}

#[test]
fn error_on_second_page_still_ends_job() {
    let (r, out) = run_with(&truncated_second_page(), false);
    assert!(matches!(r, Err(FilterError::Raster(_))), "{r:?}");
    assert_eq!(decode(&out).unwrap().pages.len(), 1);
}

#[test]
fn truncation_after_cancel_is_cancelled() {
    let data = truncated_second_page();
    let cancel = AtomicBool::new(false);
    let mut out = Vec::new();
    let mut log = Vec::new();
    let input = CancelAtEof {
        data: &data,
        cancel: &cancel,
    };
    let r = run(input, &mut out, &cancel, &mut log);
    assert_eq!(r.unwrap(), Outcome::Cancelled { pages: 1 });
    assert_eq!(decode(&out).unwrap().pages.len(), 1);
}
