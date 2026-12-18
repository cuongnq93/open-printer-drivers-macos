use cups_raster::*;
use std::io::Cursor;

fn header(width: u32, height: u32, bpp: u32, cspace: u32) -> PageHeader {
    PageHeader {
        hw_resolution: [600, 600],
        page_size: [595, 842],
        width,
        height,
        bits_per_color: 8,
        bits_per_pixel: bpp,
        bytes_per_line: width * bpp / 8,
        color_order: 0,
        color_space: cspace,
        page_size_name: "A4".into(),
        ..Default::default()
    }
}

fn stream(sync: &[u8; 4], endian: Endian, pages: &[(PageHeader, Vec<u8>)]) -> Vec<u8> {
    let mut s = sync.to_vec();
    for (h, data) in pages {
        s.extend(h.to_bytes(endian));
        s.extend(data);
    }
    s
}

#[test]
fn v3_little_endian_two_pages() {
    let h = header(4, 2, 8, CSPACE_W);
    let p1 = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let p2 = vec![9; 8];
    let data = stream(b"3SaR", Endian::Little, &[(h.clone(), p1), (h.clone(), p2)]);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    assert_eq!(r.version(), Version::V3);
    assert_eq!(r.endian(), Endian::Little);

    assert_eq!(r.next_page().unwrap(), Some(h.clone()));
    assert_eq!(r.read_line().unwrap(), Some(&[1, 2, 3, 4][..]));
    assert_eq!(r.read_line().unwrap(), Some(&[5, 6, 7, 8][..]));
    assert_eq!(r.read_line().unwrap(), None);

    assert_eq!(r.next_page().unwrap(), Some(h));
    assert_eq!(r.read_line().unwrap(), Some(&[9; 4][..]));
    assert_eq!(r.read_line().unwrap(), Some(&[9; 4][..]));
    assert_eq!(r.read_line().unwrap(), None);
    assert_eq!(r.next_page().unwrap(), None);
}

#[test]
fn v3_big_endian_header_fields() {
    let h = header(4808, 1, 24, CSPACE_RGB);
    let data = stream(b"RaS3", Endian::Big, &[(h.clone(), vec![0; 4808 * 3])]);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    assert_eq!(r.endian(), Endian::Big);
    let got = r.next_page().unwrap().unwrap();
    assert_eq!(got, h);
    assert_eq!(got.bytes_per_pixel(), 3);
}

#[test]
fn v2_compressed_lines() {
    // RGB, 4 pixels wide, 3 lines high.
    let h = header(4, 3, 24, CSPACE_RGB);
    let data = vec![
        // line 0, repeated once more (becomes lines 0 and 1)
        1, 1, 10, 20, 30, // 2 identical pixels
        255, 1, 2, 3, 4, 5, 6, // 257-255 = 2 pixel literal
        // line 2
        0, 0, 7, 8, 9,   // 1 pixel
        128, // the rest of the line is white
    ];
    let s = stream(b"2SaR", Endian::Little, &[(h, data)]);
    let mut r = RasterReader::new(Cursor::new(s)).unwrap();
    assert_eq!(r.version(), Version::V2);
    r.next_page().unwrap().unwrap();
    let row01 = [10, 20, 30, 10, 20, 30, 1, 2, 3, 4, 5, 6];
    assert_eq!(r.read_line().unwrap(), Some(&row01[..]));
    assert_eq!(r.read_line().unwrap(), Some(&row01[..]));
    let row2 = [7, 8, 9, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    assert_eq!(r.read_line().unwrap(), Some(&row2[..]));
    assert_eq!(r.read_line().unwrap(), None);
    assert_eq!(r.next_page().unwrap(), None);
}

#[test]
fn next_page_skips_unread_lines() {
    let h1 = header(2, 3, 8, CSPACE_W);
    let mut h2 = header(2, 1, 8, CSPACE_W);
    h2.page_size_name = "Letter".into();
    let data = stream(
        b"3SaR",
        Endian::Little,
        &[(h1, vec![0; 6]), (h2.clone(), vec![42, 43])],
    );
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    r.next_page().unwrap().unwrap();
    r.read_line().unwrap();
    assert_eq!(r.next_page().unwrap(), Some(h2));
    assert_eq!(r.read_line().unwrap(), Some(&[42, 43][..]));
}

#[test]
fn bad_sync() {
    let err = RasterReader::new(Cursor::new(b"%PDF-1.7".to_vec()))
        .err()
        .unwrap();
    assert!(matches!(err, RasterError::BadSync(s) if &s == b"%PDF"));
}

#[test]
fn truncated_page_data() {
    let h = header(4, 2, 8, CSPACE_W);
    let data = stream(b"3SaR", Endian::Little, &[(h, vec![1, 2, 3, 4, 5])]);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    r.next_page().unwrap().unwrap();
    r.read_line().unwrap().unwrap();
    assert!(matches!(r.read_line(), Err(RasterError::Truncated)));
}

#[test]
fn truncated_header() {
    let h = header(4, 2, 8, CSPACE_W);
    let mut data = stream(b"3SaR", Endian::Little, &[(h, vec![0; 8])]);
    data.truncate(4 + 100);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    assert!(matches!(r.next_page(), Err(RasterError::Truncated)));
}

#[test]
fn rejects_banded_color_order() {
    let mut h = header(4, 1, 8, CSPACE_W);
    h.color_order = 1;
    let data = stream(b"3SaR", Endian::Little, &[(h, vec![0; 4])]);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    assert!(matches!(r.next_page(), Err(RasterError::Unsupported(_))));
}

#[test]
fn rejects_inconsistent_bytes_per_line() {
    let mut h = header(4, 1, 24, CSPACE_RGB);
    h.bytes_per_line = 13;
    let data = stream(b"3SaR", Endian::Little, &[(h, vec![0; 13])]);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    assert!(matches!(r.next_page(), Err(RasterError::Unsupported(_))));
}

#[test]
fn rejects_v1() {
    for sync in [b"tSaR", b"RaSt"] {
        let h = header(4, 1, 8, CSPACE_W);
        let data = stream(sync, Endian::Little, &[(h, vec![0; 4])]);
        let err = RasterReader::new(Cursor::new(data)).err().unwrap();
        assert!(matches!(err, RasterError::Unsupported(_)));
    }
}

#[test]
fn v2_run_overflowing_line_is_corrupt() {
    let h = header(2, 1, 8, CSPACE_W);
    let data = vec![0, 5, 0]; // 6 repeated pixels in a line only 2 wide
    let s = stream(b"2SaR", Endian::Little, &[(h, data)]);
    let mut r = RasterReader::new(Cursor::new(s)).unwrap();
    r.next_page().unwrap().unwrap();
    assert!(matches!(r.read_line(), Err(RasterError::Corrupt(_))));
}

#[test]
fn rejects_oversized_dimensions() {
    let mut h = header(4, 1, 8, CSPACE_W);
    h.height = 30_001;
    let data = stream(b"3SaR", Endian::Little, &[(h, vec![0; 4])]);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    assert!(matches!(r.next_page(), Err(RasterError::Unsupported(_))));
}
