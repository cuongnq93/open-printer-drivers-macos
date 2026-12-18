//! Giải mã từng file golden thành plane, mã hoá lại, rồi so từng byte (che byte `D`, spec §12.4).
use dcpt700w_protocol::*;
use std::path::PathBuf;

#[test]
#[ignore = "cần golden/out (golden/run.sh của driver). Chạy: cargo test --release -p dcpt700w-protocol --test golden -- --ignored"]
fn reencode_golden_files_byte_exact() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../golden/out");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("thiếu golden/out — chạy golden/run.sh")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "prn"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 48, "cần đủ 48 file golden");

    let mut levels = Vec::new();
    let mut failures = Vec::new();
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let original = std::fs::read(path).unwrap();
        let job = decode(&original).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut writer = JobWriter::new(Vec::new());
        for page in &job.pages {
            let w = page.paper.width();
            let mut buf = PageBuffer::new(page.paper, page.mode);
            let mut planes: [Vec<u8>; 4] = std::array::from_fn(|_| vec![0u8; w]);
            for j in 0..page.paper.rows() {
                for (plane, rows) in planes.iter_mut().zip(&page.planes) {
                    match &rows[j] {
                        Some(packed) => {
                            unpack_row(packed, &mut levels);
                            plane.copy_from_slice(&levels[..w]);
                        }
                        None => plane.fill(0),
                    }
                }
                buf.push_row([&planes[0], &planes[1], &planes[2], &planes[3]])
                    .unwrap();
            }
            writer.write_page(&buf).unwrap();
        }
        let encoded = writer.finish().unwrap();
        let mut expected = original;
        for page in &job.pages {
            for &o in &page.d_offsets {
                expected[o] = 0;
            }
        }
        if encoded != expected {
            let at = encoded
                .iter()
                .zip(&expected)
                .position(|(a, b)| a != b)
                .unwrap_or(encoded.len().min(expected.len()));
            failures.push(format!(
                "{name}: khác tại {at:#x} (độ dài {} vs {})",
                encoded.len(),
                expected.len()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
