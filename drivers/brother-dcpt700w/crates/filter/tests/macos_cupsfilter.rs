//! Generates real raster with macOS cupsfilter using the project's PPD and feeds it through the filter (spec §12.7).
#![cfg(target_os = "macos")]

use cups_raster::RasterReader;
use dcpt700w_protocol::{decode, Mode, Paper};
use rastertobrt700w::setup::PageSetup;
use rastertobrt700w::{run, Outcome};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicBool;

fn cupsfilter(args: &[&str]) -> Vec<u8> {
    let out = Command::new("/usr/sbin/cupsfilter")
        .args(args)
        .output()
        .expect("run /usr/sbin/cupsfilter");
    assert!(
        out.status.success(),
        "cupsfilter {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

#[test]
#[ignore = "macOS only: cargo test -p rastertobrt700w --test macos_cupsfilter -- --ignored --nocapture"]
fn real_macos_raster_color_and_mono() {
    let driver = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ppd = driver.join("macos/OpenT700W.ppd");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cupsfilter");
    std::fs::create_dir_all(&dir).unwrap();
    let txt = dir.join("page.txt");
    std::fs::write(&txt, "OpenT700W test page\n\nXin chao DCP-T700W.\n").unwrap();
    let pdf = dir.join("page.pdf");
    std::fs::write(
        &pdf,
        cupsfilter(&["-m", "application/pdf", txt.to_str().unwrap()]),
    )
    .unwrap();

    for (model, mode) in [("RGB", Mode::Color), ("Gray", Mode::Mono)] {
        let raster = cupsfilter(&[
            "-p",
            ppd.to_str().unwrap(),
            "-m",
            "application/vnd.cups-raster",
            "-o",
            &format!("ColorModel={model}"),
            "-o",
            "PageSize=A4",
            pdf.to_str().unwrap(),
        ]);
        let mut reader = RasterReader::new(&raster[..]).unwrap();
        let h = reader.next_page().unwrap().expect("at least one page");
        eprintln!(
            "{model}: {:?} {:?}, HWResolution {:?}, PageSize {:?}, {}x{}, {} bpp, cupsColorSpace {}, ImagingBoundingBox {:?}",
            reader.version(),
            reader.endian(),
            h.hw_resolution,
            h.page_size,
            h.width,
            h.height,
            h.bits_per_pixel,
            h.color_space,
            h.imaging_bbox
        );

        let setup = PageSetup::from_header(&h).unwrap();
        assert_eq!((setup.left_crop_px, setup.top_skip_rows), (0, 0));

        let cancel = AtomicBool::new(false);
        let mut out = Vec::new();
        let mut log = Vec::new();
        let outcome = run(&raster[..], &mut out, &cancel, &mut log).unwrap();
        assert!(matches!(outcome, Outcome::Completed { pages } if pages >= 1));
        let job = decode(&out).unwrap();
        let page = &job.pages[0];
        assert_eq!((page.paper, page.mode), (Paper::A4, mode));
        assert!(
            page.planes[3].iter().any(Option::is_some),
            "black text must have K ink"
        );
    }
}
