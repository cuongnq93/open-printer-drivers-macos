use dcpt700w_protocol::*;

fn dot_job() -> Vec<u8> {
    let mut p = PageBuffer::new(Paper::A4, Mode::Mono);
    let zero = vec![0u8; 4808];
    let mut dot = zero.clone();
    dot[100] = 3;
    for j in 0..3434 {
        let k = if j == 100 { &dot } else { &zero };
        p.push_row([&zero, &zero, &zero, k]).unwrap();
    }
    let mut w = JobWriter::new(Vec::new());
    w.write_page(&p).unwrap();
    w.finish().unwrap()
}

#[test]
fn summarize_dot_page() {
    let job = decode(&dot_job()).unwrap();
    let s = brdump::summarize(&job);
    assert!(s.contains("pages: 1"), "{s}");
    assert!(s.contains("page 1: A4 Mono"), "{s}");
    assert!(s.contains("plane K: 1 rows with ink"), "{s}");
    assert!(s.contains("pass f=618 D=- G=1"), "{s}");
}

#[test]
fn pgm_marks_dot() {
    let job = decode(&dot_job()).unwrap();
    let mut out = Vec::new();
    brdump::write_pgm(&mut out, &job.pages[0], 3).unwrap();
    let header = b"P5\n4808 3434\n255\n";
    assert_eq!(&out[..header.len()], header);
    let pixels = &out[header.len()..];
    assert_eq!(pixels.len(), 4808 * 3434);
    assert_eq!(pixels[100 * 4808 + 100], 255 - 3 * 63);
    assert_eq!(pixels.iter().filter(|&&v| v != 255).count(), 1);
}

#[test]
fn reencode_clears_d_flags() {
    let original = dot_job();
    let job = decode(&original).unwrap();
    assert_eq!(brdump::reencode(&job).unwrap(), original);
}
