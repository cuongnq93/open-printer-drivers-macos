# DCP-T700W Rust driver: Kế hoạch 1 (giải mã giao thức và nền tảng) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dựng bộ golden từ filter gốc của Brother, giải mã giao thức thành `docs/protocol.md`, và xây hai crate không phụ thuộc giao thức: `cups-raster` (đọc CUPS Raster) và `brimage` (pipeline màu và halftone v1).

**Architecture:** Một Cargo workspace. `tools/mkpage` sinh ảnh thử PPM. `golden/` chạy `brdcpt700wfilter` gốc trong container `linux/386` (OrbStack) để tạo file `.prn` chuẩn. `cups-raster` và `brimage` là thư viện thuần Rust, test độc lập.

**Tech Stack:** Rust stable (edition 2021), OrbStack/Docker với image `i386/debian:bookworm-slim`, shell POSIX.

**Spec:** `docs/superpowers/specs/2026-12-18-t700w-rust-driver-design.md`

## Global Constraints

- Không dùng `unsafe`, không dùng FFI (spec §7).
- Giấy phép: GPL-2.0-or-later (spec §9).
- Không commit: `*.deb`, `*.tar.gz`, `*.BCM`, `brheadpara*.bin`, `golden/out/`, `golden/in/` (spec §9).
- Máy đích: macOS arm64. Môi trường giả lập: `--platform linux/386`.
- Phạm vi v1: A4 và Letter, giấy thường, 600 dpi, màu và mono (spec §2).
- Quyết định của kế hoạch này: các crate thư viện chỉ dùng `std`, không thêm dependency ngoài.

## Phạm vi của kế hoạch này

Spec gồm giai đoạn 0 và 1. Phần giao thức (`brcmd`, `brdump`), filter `rastertobrt700w`, PPD, script cài đặt và golden test end-to-end **phụ thuộc vào nội dung `docs/protocol.md`**, nên chưa thể viết code cụ thể lúc này. Các phần đó thuộc **Kế hoạch 2**, viết sau khi Task 3 xong.

## Dữ kiện đã xác minh (spike ngày 2026-12-18)

- `brdcpt700wfilter` chạy được trong `i386/debian:bookworm-slim` trên OrbStack, sau khi chép `opt/` từ gói lpr vào `/`.
- Lệnh gọi: `brdcpt700wfilter -pi <paperinfij2> -rc <rcfile> < page.ppm > out.prn`.
- Đầu vào là PPM `P6` 600 dpi, đúng bằng vùng in theo `inf/paperinfij2`: **A4 4808×6868**, **Letter 4952×6452**. (Script `psconvertij2` gốc dựng ảnh này bằng Ghostscript với `ImagingBBox` theo `inf/ImagingArea`.)
- File rc mặc định `inf/brdcpt700wrc` có các khóa `PaperType=Letter`, `ColorOrMono=Color`, `BRResolution=600`. Giá trị mono là `ColorOrMono=Mono`.
- Trang A4 trắng, chế độ màu: ra 4829 byte. Gồm 4608 byte `0x00`, rồi `ESC | 01 00 0E ESC @ ESC | …`, các lệnh một chữ cái (`R`, `IAM`, `D`, `N`, `P`, `T`, `S`, `J`, `I`, `U`, `Q`, `X`), một chuỗi lặp `F @ 01` / `F @ =`, và kết thúc bằng `0C ESC @`.

## Cấu trúc file

```
Cargo.toml                       workspace
LICENSE                          GPL-2.0 (chép từ file Copying của gói GPL)
.dockerignore
tools/mkpage/                    sinh ảnh thử PPM
  Cargo.toml, src/lib.rs, src/main.rs, tests/patterns.rs
golden/
  Dockerfile                     image linux/386 có filter gốc
  gen-in-container.sh            chạy filter cho mọi ảnh × chế độ
  run.sh                         chạy trên host: sinh ảnh, build image, chạy
docs/protocol.md                 kết quả giải mã giao thức
crates/cups-raster/
  Cargo.toml, src/lib.rs, src/error.rs, src/header.rs, src/reader.rs, tests/read.rs
crates/brimage/
  Cargo.toml, src/lib.rs, src/color.rs, src/dither.rs, src/pipeline.rs, tests/pipeline.rs
```

---

### Task 1: Toolchain, workspace và công cụ `mkpage`

**Files:**
- Create: `Cargo.toml`, `LICENSE`, `tools/mkpage/Cargo.toml`, `tools/mkpage/src/lib.rs`, `tools/mkpage/src/main.rs`, `tools/mkpage/tests/patterns.rs`

**Interfaces:**
- Produces: binary `mkpage`. `mkpage --list` in mỗi tên mẫu một dòng. `mkpage <pattern> <width> <height> <out|->` ghi PPM P6. Tên mẫu: `white black cyan magenta yellow red green blue grayramp dot rect hline`. Hằng số vị trí: dot tại (x=100, y=200). rect đen x∈[600,1200), y∈[1200,1800). hline đen ở dòng y=300.

- [ ] **Step 1: Cài Rust**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
cargo --version
```
Expected: in ra `cargo 1.x.y`.

- [ ] **Step 2: Tạo workspace và LICENSE**

`Cargo.toml`:
```toml
[workspace]
resolver = "2"
members = ["crates/*", "tools/*"]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "GPL-2.0-or-later"
```

```bash
tar xzf dcpt700w_cupswrapper_GPL_source_3.0.2-0.tar.gz -O dcpt700w_cupswrapper_GPL_source_3.0.2-0/Copying > LICENSE
head -3 LICENSE
```
Expected: dòng đầu chứa `GNU GENERAL PUBLIC LICENSE`.

`tools/mkpage/Cargo.toml`:
```toml
[package]
name = "mkpage"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false
```

Tạo thư mục rỗng `crates/` bằng `mkdir -p crates` để glob của workspace hợp lệ.

- [ ] **Step 3: Viết test (chưa có code)**

`tools/mkpage/tests/patterns.rs`:
```rust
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
        assert!(!p.name().contains('-'), "tên mẫu không được chứa '-'");
    }
    assert_eq!(Pattern::from_name("nope"), None);
}
```

- [ ] **Step 4: Chạy test, xác nhận fail**

Run: `cargo test -p mkpage`
Expected: lỗi biên dịch `unresolved import mkpage::pixel` (hoặc tương tự).

- [ ] **Step 5: Viết `lib.rs` và `main.rs`**

`tools/mkpage/src/lib.rs`:
```rust
//! Sinh ảnh thử PPM (P6) có điểm ảnh biết trước, làm đầu vào cho filter gốc.
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    White, Black, Cyan, Magenta, Yellow, Red, Green, Blue, GrayRamp, Dot, Rect, HLine,
}

pub const DOT: (u32, u32) = (100, 200);
/// (x0, y0, x1, y1), x1 và y1 không bao gồm.
pub const RECT: (u32, u32, u32, u32) = (600, 1200, 1200, 1800);
pub const HLINE_Y: u32 = 300;

const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

impl Pattern {
    pub const ALL: [Pattern; 12] = [
        Pattern::White, Pattern::Black, Pattern::Cyan, Pattern::Magenta, Pattern::Yellow,
        Pattern::Red, Pattern::Green, Pattern::Blue, Pattern::GrayRamp, Pattern::Dot,
        Pattern::Rect, Pattern::HLine,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Pattern::White => "white",
            Pattern::Black => "black",
            Pattern::Cyan => "cyan",
            Pattern::Magenta => "magenta",
            Pattern::Yellow => "yellow",
            Pattern::Red => "red",
            Pattern::Green => "green",
            Pattern::Blue => "blue",
            Pattern::GrayRamp => "grayramp",
            Pattern::Dot => "dot",
            Pattern::Rect => "rect",
            Pattern::HLine => "hline",
        }
    }

    pub fn from_name(s: &str) -> Option<Pattern> {
        Self::ALL.into_iter().find(|p| p.name() == s)
    }
}

/// Màu của điểm (x, y) trong ảnh rộng `w`.
pub fn pixel(p: Pattern, x: u32, y: u32, w: u32) -> [u8; 3] {
    match p {
        Pattern::White => WHITE,
        Pattern::Black => BLACK,
        Pattern::Cyan => [0, 255, 255],
        Pattern::Magenta => [255, 0, 255],
        Pattern::Yellow => [255, 255, 0],
        Pattern::Red => [255, 0, 0],
        Pattern::Green => [0, 255, 0],
        Pattern::Blue => [0, 0, 255],
        Pattern::GrayRamp => {
            let step = (x as u64 * 256 / w as u64).min(255) as u8;
            let v = 255 - step;
            [v, v, v]
        }
        Pattern::Dot => if (x, y) == DOT { BLACK } else { WHITE },
        Pattern::Rect => {
            let (x0, y0, x1, y1) = RECT;
            if x >= x0 && x < x1 && y >= y0 && y < y1 { BLACK } else { WHITE }
        }
        Pattern::HLine => if y == HLINE_Y { BLACK } else { WHITE },
    }
}

pub fn write_ppm<W: Write>(out: &mut W, p: Pattern, w: u32, h: u32) -> io::Result<()> {
    write!(out, "P6\n{} {}\n255\n", w, h)?;
    let mut row = vec![0u8; w as usize * 3];
    for y in 0..h {
        for x in 0..w {
            let i = x as usize * 3;
            row[i..i + 3].copy_from_slice(&pixel(p, x, y, w));
        }
        out.write_all(&row)?;
    }
    Ok(())
}
```

`tools/mkpage/src/main.rs`:
```rust
use mkpage::{write_ppm, Pattern};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--list") {
        for p in Pattern::ALL {
            println!("{}", p.name());
        }
        return ExitCode::SUCCESS;
    }
    if args.len() != 4 {
        eprintln!("usage: mkpage --list | mkpage <pattern> <width> <height> <out.ppm|->");
        return ExitCode::from(2);
    }
    let Some(p) = Pattern::from_name(&args[0]) else {
        eprintln!("mkpage: mẫu không hợp lệ: {}", args[0]);
        return ExitCode::from(2);
    };
    let (Ok(w), Ok(h)) = (args[1].parse::<u32>(), args[2].parse::<u32>()) else {
        eprintln!("mkpage: width/height phải là số nguyên dương");
        return ExitCode::from(2);
    };
    let result = if args[3] == "-" {
        let mut out = BufWriter::new(io::stdout().lock());
        write_ppm(&mut out, p, w, h).and_then(|_| out.flush())
    } else {
        File::create(&args[3]).and_then(|f| {
            let mut out = BufWriter::new(f);
            write_ppm(&mut out, p, w, h).and_then(|_| out.flush())
        })
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mkpage: {e}");
            ExitCode::FAILURE
        }
    }
}
```

- [ ] **Step 6: Chạy test, xác nhận pass**

Run: `cargo test -p mkpage`
Expected: `4 passed`.

Run: `cargo run -q -p mkpage -- --list | wc -l`
Expected: `12`.

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml Cargo.lock LICENSE tools/mkpage
git commit -m "feat(mkpage): workspace và công cụ sinh ảnh thử PPM"
```

---

### Task 2: Bộ golden chạy filter gốc trong `linux/386`

**Files:**
- Create: `golden/Dockerfile`, `golden/gen-in-container.sh`, `golden/run.sh`, `.dockerignore`
- Modify: `.gitignore` (thêm `golden/in/`)

**Interfaces:**
- Consumes: binary `mkpage` (Task 1).
- Produces: `golden/out/<pattern>-<paper>-<mode>.prn` và `.log`, với `<paper>` ∈ {`A4`, `Letter`}, `<mode>` ∈ {`Color`, `Mono`}. Tổng cộng 12 × 2 × 2 = 48 file `.prn`. Đầu vào giữ ở `golden/in/<pattern>-<paper>.ppm.gz`.

- [ ] **Step 1: Kiểm tra OrbStack đang chạy**

```bash
open -a OrbStack
docker info --format '{{.OperatingSystem}}'
```
Expected: `OrbStack`.

- [ ] **Step 2: Viết `golden/Dockerfile`**

```dockerfile
FROM --platform=linux/386 i386/debian:bookworm-slim
COPY dcpt700wlpr-3.0.2-0.i386.deb /tmp/lpr.deb
RUN dpkg -x /tmp/lpr.deb / && rm /tmp/lpr.deb
COPY golden/gen-in-container.sh /usr/local/bin/gen
RUN chmod 755 /usr/local/bin/gen
ENTRYPOINT ["/usr/local/bin/gen"]
```

Dùng `dpkg -x` thay cho `dpkg -i` để không chạy script postinst (script này gọi lpd/lprng, không cần ở đây).

`.dockerignore`:
```
target
golden/out
golden/in
.git
```

- [ ] **Step 3: Viết `golden/gen-in-container.sh`**

```sh
#!/bin/sh
# Chạy trong container: mọi /in/*.ppm.gz × {Color, Mono} → /out/*.prn
set -eu
BR=/opt/brother/Printers/dcpt700w
fail=0
for gz in /in/*.ppm.gz; do
  base=$(basename "$gz" .ppm.gz)      # ví dụ: black-A4
  paper=${base##*-}
  for mode in Color Mono; do
    rc=/tmp/rc-$paper-$mode
    sed -e "s/^PaperType=.*/PaperType=$paper/" \
        -e "s/^ColorOrMono=.*/ColorOrMono=$mode/" \
        "$BR/inf/brdcpt700wrc" > "$rc"
    if ! gzip -dc "$gz" | "$BR/lpd/brdcpt700wfilter" -pi "$BR/inf/paperinfij2" -rc "$rc" \
         > "/out/$base-$mode.prn" 2> "/out/$base-$mode.log"; then
      echo "FAIL: $base-$mode" >&2
      fail=1
    fi
  done
done
exit $fail
```

- [ ] **Step 4: Viết `golden/run.sh`**

```sh
#!/bin/sh
# Chạy trên host macOS: sinh ảnh thử, build image, chạy filter gốc.
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
IN="$ROOT/golden/in"
OUT="$ROOT/golden/out"
mkdir -p "$IN" "$OUT"

cargo build --release -q -p mkpage --manifest-path "$ROOT/Cargo.toml"
MK="$ROOT/target/release/mkpage"

for spec in A4:4808:6868 Letter:4952:6452; do
  paper=${spec%%:*}; rest=${spec#*:}; w=${rest%%:*}; h=${rest#*:}
  for p in $("$MK" --list); do
    "$MK" "$p" "$w" "$h" - | gzip -1 > "$IN/$p-$paper.ppm.gz"
  done
done

docker build -q --platform linux/386 -f "$ROOT/golden/Dockerfile" -t t700w-golden "$ROOT" >/dev/null
docker run --rm --platform linux/386 -v "$IN:/in:ro" -v "$OUT:/out" t700w-golden
echo "prn files: $(ls "$OUT"/*.prn | wc -l | tr -d ' ')"
```

```bash
chmod +x golden/run.sh golden/gen-in-container.sh
printf 'golden/in/\n' >> .gitignore
```

- [ ] **Step 5: Chạy và kiểm tra**

Run: `golden/run.sh`
Expected: dòng cuối là `prn files: 48`, không có dòng `FAIL:`.

Run: `ls -la golden/out/white-A4-Color.prn && find golden/out -name '*.log' -size +0 | head`
Expected: `white-A4-Color.prn` dài 4829 byte (khớp spike). Không file `.log` nào có nội dung. Nếu có, đọc log và ghi lại trong `docs/protocol.md`.

- [ ] **Step 6: Kiểm tra tính tất định**

```bash
shasum golden/out/*.prn > /tmp/t700w-run1.sha
golden/run.sh
shasum golden/out/*.prn | diff /tmp/t700w-run1.sha - && echo DETERMINISTIC
```
Expected: in `DETERMINISTIC`. Nếu có file khác nhau, ghi vào `docs/protocol.md` là "trường thay đổi theo lần chạy" (ví dụ ngày giờ hoặc ID job), kèm vị trí byte, để Kế hoạch 2 bỏ qua trường đó khi so sánh.

- [ ] **Step 7: Commit**

```bash
git add golden/Dockerfile golden/gen-in-container.sh golden/run.sh .dockerignore .gitignore
git commit -m "feat(golden): chạy filter gốc trong linux/386 để tạo file .prn chuẩn"
```

---

### Task 3: Giải mã giao thức và viết `docs/protocol.md`

Đây là task điều tra, không theo TDD. Đầu ra là tài liệu đủ chi tiết để Kế hoạch 2 viết `brcmd` và `brdump` mà không phải đoán. Mọi khẳng định trong tài liệu phải trích được bằng chứng: tên file golden và offset byte.

**Files:**
- Create: `docs/protocol.md`

**Interfaces:**
- Consumes: `golden/out/*.prn` (Task 2).
- Produces: `docs/protocol.md` với các mục ở Step 1. Kế hoạch 2 dựa vào đúng các tên mục này.

- [ ] **Step 1: Tạo khung tài liệu**

`docs/protocol.md`:
```markdown
# Giao thức lệnh của Brother DCP-T700W (giải mã từ brdcpt700wfilter 3.0.2)

Bằng chứng: các file golden `golden/out/<pattern>-<paper>-<mode>.prn` (tạo bằng `golden/run.sh`).

## 1. Cấu trúc tổng thể của một job
## 2. Phần đệm đầu job
## 3. Header job (trước trang đầu)
## 4. Header trang: các trường phụ thuộc khổ giấy và chế độ màu
## 5. Lệnh bỏ qua dòng trắng
## 6. Lệnh dữ liệu raster: mã lệnh, độ dài, chọn plane
## 7. Định dạng dữ liệu một dòng: số bit/pixel, cỡ giọt, thứ tự bit
## 8. Nén
## 9. Thứ tự plane màu và chế độ mono
## 10. Toạ độ ngang: ánh xạ cột pixel → byte
## 11. Kết thúc trang và kết thúc job
## 12. Các trường thay đổi theo lần chạy
## 13. Câu hỏi còn mở
```

- [ ] **Step 2: Mục 1–4, header và các trường phụ thuộc cấu hình**

```bash
cd golden/out
xxd white-A4-Color.prn | sed -n '285,300p'          # sau phần đệm 4608 byte = 0x1200
cmp -l white-A4-Color.prn white-Letter-Color.prn | head -40
cmp -l white-A4-Color.prn white-A4-Mono.prn | head -40
```
Ghi lại: độ dài phần đệm và nó có cố định không; từng lệnh trong header (mã lệnh, độ dài tham số, giá trị). Các byte khác nhau giữa A4 và Letter là trường khổ giấy, khác nhau giữa Color và Mono là trường chế độ màu. Thử giải nghĩa mỗi trường bằng các số đã biết: 4808/4952 px rộng, 6868/6452 px cao, 600 dpi.

- [ ] **Step 3: Mục 5, lệnh bỏ dòng trắng**

So `white-A4-Color.prn` (6868 dòng trắng) với `white-Letter-Color.prn` (6452 dòng). Đếm số lệnh `F` và giải tham số của chúng (thử little-endian và big-endian u16) sao cho tổng khớp chiều cao trang. Ghi rõ đơn vị (dòng 600 dpi hay đơn vị khác) và giá trị tối đa của mỗi lệnh.

- [ ] **Step 4: Mục 6–8, dữ liệu raster**

```bash
cmp -l white-A4-Color.prn hline-A4-Color.prn | head -60
xxd hline-A4-Color.prn | less       # tìm khối khác với trang trắng
xxd dot-A4-Color.prn | less
xxd rect-A4-Color.prn | less
```
- `hline` (một dòng đen kín, y=300) cho thấy lệnh dữ liệu, cách đếm độ dài và vị trí theo chiều dọc. Khối này phải nằm sau khoảng 300 dòng được bỏ qua.
- `dot` (một điểm tại x=100, y=200) cho thấy số bit mỗi pixel và cách đánh địa chỉ cột.
- `rect` (vùng đen x 600..1199, y 1200..1799) cho thấy nén: so độ dài dữ liệu của dòng có đoạn đen dài với dòng `dot`.

Nếu dữ liệu trông ngẫu nhiên hoặc không khớp kiểu nén phổ biến nào (RLE kiểu PackBits, TIFF, delta-row, JPEG có marker `FF D8`), chuyển sang Step 7.

- [ ] **Step 5: Mục 9, plane màu và mono**

So các trang `cyan`, `magenta`, `yellow`, `black` ở chế độ Color: plane nào xuất hiện, theo thứ tự nào, có byte chọn plane không. So `black-A4-Color` với `black-A4-Mono`, rồi `grayramp-A4-Color` với `grayramp-A4-Mono`. Mono chỉ dùng K hay có trộn thêm C/M/Y (composite black)? So `red`/`green`/`blue` để xác nhận các plane chồng lên nhau.

- [ ] **Step 6: Mục 10–13**

Xác định từ `dot`: pixel x=100 nằm ở byte và bit nào trong dòng, và có lề trái nào được thêm không. Ghi lệnh kết thúc trang/job. Ghi các trường thay đổi theo lần chạy (từ Task 2 Step 6). Ghi những gì chưa giải thích được vào "Câu hỏi còn mở".

- [ ] **Step 7 (chỉ khi cần): đọc mã bằng Ghidra**

Chỉ làm khi Step 4 hoặc Step 5 không kết luận được.
```bash
brew install --cask ghidra
```
Import `brdcpt700wfilter` (x86:LE:32, ELF). Tìm hàm ghi ra stdout (gọi `fwrite`/`write`) có mã lệnh vừa tìm thấy làm hằng số, rồi lần ngược lên hàm nén. Chỉ chép lại **thuật toán** (mô tả bằng lời và giả mã) vào `docs/protocol.md` mục 8. Không chép code đã dịch ngược vào repo.

- [ ] **Step 8: Kiểm tra lại độ đầy đủ**

Mở lần lượt `white-A4-Color.prn`, `hline-A4-Color.prn`, `grayramp-A4-Mono.prn` và đi hết từ byte đầu tới byte cuối theo `docs/protocol.md`. Mọi byte phải thuộc một lệnh được mô tả. Mục 13 chỉ được còn những câu hỏi không ảnh hưởng tới v1.

- [ ] **Step 9: Commit**

```bash
git add docs/protocol.md
git commit -m "docs: giải mã giao thức lệnh của DCP-T700W"
```

---

### Task 4: Crate `cups-raster`

Đọc luồng CUPS Raster v1, v2 (nén) và v3, cả big-endian lẫn little-endian. Chỉ hỗ trợ kiểu chunky (`cupsColorOrder = 0`) với số bit/pixel chia hết cho 8.

**Files:**
- Create: `crates/cups-raster/Cargo.toml`, `src/lib.rs`, `src/error.rs`, `src/header.rs`, `src/reader.rs`, `tests/read.rs`

**Interfaces:**
- Produces:
  - `cups_raster::RasterReader<R: Read>`:
    - `RasterReader::new(r: R) -> Result<Self, RasterError>`: đọc sync word.
    - `fn version(&self) -> Version`, `fn endian(&self) -> Endian`.
    - `fn next_page(&mut self) -> Result<Option<PageHeader>, RasterError>`: tự bỏ qua các dòng chưa đọc của trang trước. Trả về `None` khi hết luồng.
    - `fn read_line(&mut self) -> Result<Option<&[u8]>, RasterError>`: trả về `bytes_per_line` byte. Trả về `None` khi hết trang.
  - `cups_raster::PageHeader` với các trường `pub`: `hw_resolution: [u32; 2]`, `imaging_bbox: [u32; 4]`, `num_copies: u32`, `page_size: [u32; 2]`, `width: u32`, `height: u32`, `bits_per_color: u32`, `bits_per_pixel: u32`, `bytes_per_line: u32`, `color_order: u32`, `color_space: u32`, `page_size_name: String`. Có `Default`, `fn to_bytes(&self, Endian) -> Vec<u8>` và `fn bytes_per_pixel(&self) -> usize`.
  - Hằng số `HEADER_LEN = 1796`, `CSPACE_W = 0`, `CSPACE_RGB = 1`, `CSPACE_SW = 18`, `CSPACE_SRGB = 19`.
  - `cups_raster::{Endian, Version, RasterError}`. `RasterError` gồm các biến thể `Io(io::Error)`, `BadSync([u8; 4])`, `Truncated`, `Unsupported(String)`, `Corrupt(String)`.

- [ ] **Step 1: Tạo crate**

`crates/cups-raster/Cargo.toml`:
```toml
[package]
name = "cups-raster"
version.workspace = true
edition.workspace = true
license.workspace = true
```

`crates/cups-raster/src/lib.rs`:
```rust
//! Đọc luồng CUPS Raster (v1, v2 nén, v3), không dùng libcups.
#![forbid(unsafe_code)]

mod error;
mod header;
mod reader;

pub use error::RasterError;
pub use header::{
    Endian, PageHeader, CSPACE_RGB, CSPACE_SRGB, CSPACE_SW, CSPACE_W, HEADER_LEN,
};
pub use reader::{RasterReader, Version};
```

- [ ] **Step 2: Viết test (chưa có code)**

`crates/cups-raster/tests/read.rs`:
```rust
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
    // RGB, rộng 4 pixel, cao 3 dòng.
    let h = header(4, 3, 24, CSPACE_RGB);
    let data = vec![
        // dòng 0, lặp thêm 1 lần (thành dòng 0 và 1)
        1,
        1, 10, 20, 30,                // 2 pixel giống nhau
        255, 1, 2, 3, 4, 5, 6,        // 257-255 = 2 pixel literal
        // dòng 2
        0,
        0, 7, 8, 9,                   // 1 pixel
        128,                          // phần còn lại của dòng là trắng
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
    let data = stream(b"3SaR", Endian::Little, &[(h1, vec![0; 6]), (h2.clone(), vec![42, 43])]);
    let mut r = RasterReader::new(Cursor::new(data)).unwrap();
    r.next_page().unwrap().unwrap();
    r.read_line().unwrap();
    assert_eq!(r.next_page().unwrap(), Some(h2));
    assert_eq!(r.read_line().unwrap(), Some(&[42, 43][..]));
}

#[test]
fn bad_sync() {
    let err = RasterReader::new(Cursor::new(b"%PDF-1.7".to_vec())).err().unwrap();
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
fn v2_run_overflowing_line_is_corrupt() {
    let h = header(2, 1, 8, CSPACE_W);
    let data = vec![0, 5, 0]; // 6 pixel lặp trong dòng chỉ rộng 2
    let s = stream(b"2SaR", Endian::Little, &[(h, data)]);
    let mut r = RasterReader::new(Cursor::new(s)).unwrap();
    r.next_page().unwrap().unwrap();
    assert!(matches!(r.read_line(), Err(RasterError::Corrupt(_))));
}
```

- [ ] **Step 3: Chạy test, xác nhận fail**

Run: `cargo test -p cups-raster`
Expected: lỗi biên dịch, vì chưa có các module `error`, `header`, `reader`.

- [ ] **Step 4: Viết `error.rs`**

```rust
use std::{fmt, io};

#[derive(Debug)]
pub enum RasterError {
    Io(io::Error),
    BadSync([u8; 4]),
    Truncated,
    Unsupported(String),
    Corrupt(String),
}

impl fmt::Display for RasterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RasterError::Io(e) => write!(f, "lỗi đọc: {e}"),
            RasterError::BadSync(s) => write!(f, "sync word không hợp lệ: {s:02x?}"),
            RasterError::Truncated => write!(f, "luồng raster bị cụt"),
            RasterError::Unsupported(m) => write!(f, "không hỗ trợ: {m}"),
            RasterError::Corrupt(m) => write!(f, "dữ liệu raster hỏng: {m}"),
        }
    }
}

impl std::error::Error for RasterError {}

impl From<io::Error> for RasterError {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            RasterError::Truncated
        } else {
            RasterError::Io(e)
        }
    }
}
```

- [ ] **Step 5: Viết `header.rs`**

Offset lấy theo cấu trúc `cups_page_header2_t` của CUPS (1796 byte): bốn chuỗi 64 byte, rồi các trường `unsigned`, mỗi trường 4 byte.

```rust
use crate::RasterError;

pub const HEADER_LEN: usize = 1796;

pub const CSPACE_W: u32 = 0;
pub const CSPACE_RGB: u32 = 1;
pub const CSPACE_SW: u32 = 18;
pub const CSPACE_SRGB: u32 = 19;

const OFF_HW_RESOLUTION: usize = 276;
const OFF_IMAGING_BBOX: usize = 284;
const OFF_NUM_COPIES: usize = 340;
const OFF_PAGE_SIZE: usize = 352;
const OFF_WIDTH: usize = 372;
const OFF_HEIGHT: usize = 376;
const OFF_BITS_PER_COLOR: usize = 384;
const OFF_BITS_PER_PIXEL: usize = 388;
const OFF_BYTES_PER_LINE: usize = 392;
const OFF_COLOR_ORDER: usize = 396;
const OFF_COLOR_SPACE: usize = 400;
const OFF_PAGE_SIZE_NAME: usize = 1732;
const STR_LEN: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    Big,
    Little,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageHeader {
    pub hw_resolution: [u32; 2],
    pub imaging_bbox: [u32; 4],
    pub num_copies: u32,
    pub page_size: [u32; 2],
    pub width: u32,
    pub height: u32,
    pub bits_per_color: u32,
    pub bits_per_pixel: u32,
    pub bytes_per_line: u32,
    pub color_order: u32,
    pub color_space: u32,
    pub page_size_name: String,
}

fn get(buf: &[u8], off: usize, e: Endian) -> u32 {
    let b: [u8; 4] = buf[off..off + 4].try_into().unwrap();
    match e {
        Endian::Big => u32::from_be_bytes(b),
        Endian::Little => u32::from_le_bytes(b),
    }
}

fn put(buf: &mut [u8], off: usize, v: u32, e: Endian) {
    let b = match e {
        Endian::Big => v.to_be_bytes(),
        Endian::Little => v.to_le_bytes(),
    };
    buf[off..off + 4].copy_from_slice(&b);
}

impl PageHeader {
    pub fn parse(buf: &[u8], e: Endian) -> Result<Self, RasterError> {
        assert_eq!(buf.len(), HEADER_LEN);
        let name = &buf[OFF_PAGE_SIZE_NAME..OFF_PAGE_SIZE_NAME + STR_LEN];
        let end = name.iter().position(|&b| b == 0).unwrap_or(STR_LEN);
        let h = PageHeader {
            hw_resolution: [get(buf, OFF_HW_RESOLUTION, e), get(buf, OFF_HW_RESOLUTION + 4, e)],
            imaging_bbox: [
                get(buf, OFF_IMAGING_BBOX, e),
                get(buf, OFF_IMAGING_BBOX + 4, e),
                get(buf, OFF_IMAGING_BBOX + 8, e),
                get(buf, OFF_IMAGING_BBOX + 12, e),
            ],
            num_copies: get(buf, OFF_NUM_COPIES, e),
            page_size: [get(buf, OFF_PAGE_SIZE, e), get(buf, OFF_PAGE_SIZE + 4, e)],
            width: get(buf, OFF_WIDTH, e),
            height: get(buf, OFF_HEIGHT, e),
            bits_per_color: get(buf, OFF_BITS_PER_COLOR, e),
            bits_per_pixel: get(buf, OFF_BITS_PER_PIXEL, e),
            bytes_per_line: get(buf, OFF_BYTES_PER_LINE, e),
            color_order: get(buf, OFF_COLOR_ORDER, e),
            color_space: get(buf, OFF_COLOR_SPACE, e),
            page_size_name: String::from_utf8_lossy(&name[..end]).into_owned(),
        };
        h.validate()?;
        Ok(h)
    }

    fn validate(&self) -> Result<(), RasterError> {
        if self.color_order != 0 {
            return Err(RasterError::Unsupported(format!(
                "cupsColorOrder={} (chỉ hỗ trợ chunky = 0)",
                self.color_order
            )));
        }
        if self.width == 0 || self.height == 0 {
            return Err(RasterError::Unsupported(format!(
                "kích thước trang {}x{}",
                self.width, self.height
            )));
        }
        if self.bits_per_pixel == 0 || self.bits_per_pixel % 8 != 0 {
            return Err(RasterError::Unsupported(format!(
                "cupsBitsPerPixel={}",
                self.bits_per_pixel
            )));
        }
        let expected = self.width as u64 * self.bits_per_pixel as u64 / 8;
        if self.bytes_per_line as u64 != expected {
            return Err(RasterError::Unsupported(format!(
                "cupsBytesPerLine={} (mong đợi {expected})",
                self.bytes_per_line
            )));
        }
        Ok(())
    }

    pub fn bytes_per_pixel(&self) -> usize {
        (self.bits_per_pixel / 8) as usize
    }

    /// Byte dùng để tô "phần còn lại của dòng" trong nén v2: trắng là 0xFF với không gian màu cộng.
    pub(crate) fn blank_byte(&self) -> u8 {
        match self.color_space {
            0 | 1 | 17 | 18 | 19 | 20 => 0xFF,
            _ => 0x00,
        }
    }

    pub fn to_bytes(&self, e: Endian) -> Vec<u8> {
        let mut b = vec![0u8; HEADER_LEN];
        put(&mut b, OFF_HW_RESOLUTION, self.hw_resolution[0], e);
        put(&mut b, OFF_HW_RESOLUTION + 4, self.hw_resolution[1], e);
        for (i, v) in self.imaging_bbox.iter().enumerate() {
            put(&mut b, OFF_IMAGING_BBOX + 4 * i, *v, e);
        }
        put(&mut b, OFF_NUM_COPIES, self.num_copies, e);
        put(&mut b, OFF_PAGE_SIZE, self.page_size[0], e);
        put(&mut b, OFF_PAGE_SIZE + 4, self.page_size[1], e);
        put(&mut b, OFF_WIDTH, self.width, e);
        put(&mut b, OFF_HEIGHT, self.height, e);
        put(&mut b, OFF_BITS_PER_COLOR, self.bits_per_color, e);
        put(&mut b, OFF_BITS_PER_PIXEL, self.bits_per_pixel, e);
        put(&mut b, OFF_BYTES_PER_LINE, self.bytes_per_line, e);
        put(&mut b, OFF_COLOR_ORDER, self.color_order, e);
        put(&mut b, OFF_COLOR_SPACE, self.color_space, e);
        let name = self.page_size_name.as_bytes();
        let n = name.len().min(STR_LEN - 1);
        b[OFF_PAGE_SIZE_NAME..OFF_PAGE_SIZE_NAME + n].copy_from_slice(&name[..n]);
        b
    }
}
```

- [ ] **Step 6: Viết `reader.rs`**

```rust
use crate::header::{Endian, PageHeader, HEADER_LEN};
use crate::RasterError;
use std::io::Read;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    V1,
    V2,
    V3,
}

pub struct RasterReader<R: Read> {
    inner: R,
    endian: Endian,
    version: Version,
    header: Option<PageHeader>,
    rows_left: u32,
    repeat_left: u8,
    line: Vec<u8>,
}

impl<R: Read> RasterReader<R> {
    pub fn new(mut inner: R) -> Result<Self, RasterError> {
        let mut sync = [0u8; 4];
        let n = read_full(&mut inner, &mut sync)?;
        let (endian, version) = match &sync[..n] {
            b"RaSt" => (Endian::Big, Version::V1),
            b"tSaR" => (Endian::Little, Version::V1),
            b"RaS2" => (Endian::Big, Version::V2),
            b"2SaR" => (Endian::Little, Version::V2),
            b"RaS3" => (Endian::Big, Version::V3),
            b"3SaR" => (Endian::Little, Version::V3),
            _ => return Err(RasterError::BadSync(sync)),
        };
        Ok(Self { inner, endian, version, header: None, rows_left: 0, repeat_left: 0, line: Vec::new() })
    }

    pub fn version(&self) -> Version {
        self.version
    }

    pub fn endian(&self) -> Endian {
        self.endian
    }

    pub fn next_page(&mut self) -> Result<Option<PageHeader>, RasterError> {
        while self.read_line()?.is_some() {}
        let mut buf = vec![0u8; HEADER_LEN];
        match read_full(&mut self.inner, &mut buf)? {
            0 => return Ok(None),
            HEADER_LEN => {}
            _ => return Err(RasterError::Truncated),
        }
        let h = PageHeader::parse(&buf, self.endian)?;
        self.rows_left = h.height;
        self.repeat_left = 0;
        self.line = vec![0u8; h.bytes_per_line as usize];
        self.header = Some(h.clone());
        Ok(Some(h))
    }

    pub fn read_line(&mut self) -> Result<Option<&[u8]>, RasterError> {
        if self.header.is_none() || self.rows_left == 0 {
            return Ok(None);
        }
        match self.version {
            Version::V1 | Version::V3 => self.inner.read_exact(&mut self.line)?,
            Version::V2 => {
                if self.repeat_left > 0 {
                    self.repeat_left -= 1;
                } else {
                    self.repeat_left = self.read_u8()?;
                    self.decode_v2_line()?;
                }
            }
        }
        self.rows_left -= 1;
        Ok(Some(&self.line))
    }

    fn read_u8(&mut self) -> Result<u8, RasterError> {
        let mut b = [0u8; 1];
        self.inner.read_exact(&mut b)?;
        Ok(b[0])
    }

    fn decode_v2_line(&mut self) -> Result<(), RasterError> {
        let h = self.header.as_ref().expect("đã có header");
        let bpp = h.bytes_per_pixel();
        let blank = h.blank_byte();
        let n = self.line.len();
        let mut pos = 0;
        while pos < n {
            let c = self.read_u8()?;
            if c == 128 {
                self.line[pos..].fill(blank);
                pos = n;
            } else if c < 128 {
                let len = (c as usize + 1) * bpp;
                if pos + len > n {
                    return Err(RasterError::Corrupt(format!("run dài {len} byte vượt quá dòng tại {pos}")));
                }
                let mut px = vec![0u8; bpp];
                self.inner.read_exact(&mut px)?;
                for chunk in self.line[pos..pos + len].chunks_exact_mut(bpp) {
                    chunk.copy_from_slice(&px);
                }
                pos += len;
            } else {
                let len = (257 - c as usize) * bpp;
                if pos + len > n {
                    return Err(RasterError::Corrupt(format!("literal dài {len} byte vượt quá dòng tại {pos}")));
                }
                self.inner.read_exact(&mut self.line[pos..pos + len])?;
                pos += len;
            }
        }
        Ok(())
    }
}

/// Đọc tới khi đầy `buf` hoặc hết luồng. Trả về số byte đã đọc.
fn read_full<R: Read>(r: &mut R, buf: &mut [u8]) -> Result<usize, RasterError> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(n)
}
```

Lưu ý về `bad_sync`: `RasterError::BadSync(sync)` trả về cả mảng 4 byte, kể cả khi luồng ngắn hơn 4 byte (phần thiếu là `0`).

- [ ] **Step 7: Chạy test, xác nhận pass**

Run: `cargo test -p cups-raster`
Expected: `10 passed`.

Run: `cargo clippy -p cups-raster -- -D warnings`
Expected: không có cảnh báo. Nếu chưa có clippy: `rustup component add clippy`.

- [ ] **Step 8: Commit**

```bash
git add crates/cups-raster Cargo.lock
git commit -m "feat(cups-raster): đọc CUPS Raster v1/v2/v3 bằng Rust thuần"
```

---

### Task 5: Crate `brimage`, pipeline màu và halftone v1

**Files:**
- Create: `crates/brimage/Cargo.toml`, `src/lib.rs`, `src/color.rs`, `src/dither.rs`, `src/pipeline.rs`, `tests/pipeline.rs`

**Interfaces:**
- Produces:
  - `brimage::InputFormat { Rgb8, Gray8 }`
  - `brimage::PlaneLine<'a> { pub c: &'a [u8], pub m: &'a [u8], pub y: &'a [u8], pub k: &'a [u8] }`. Mỗi phần tử là **mức giọt mực chưa đóng gói**, từ `0` (không mực) đến `levels - 1` (giọt lớn nhất). Việc đóng gói thành bit là của `brcmd` (Kế hoạch 2).
  - `trait brimage::ColorPipeline { fn process_line(&mut self, input: &[u8]) -> PlaneLine<'_>; fn reset_page(&mut self); }`
  - `brimage::SimplePipeline::new(width: usize, format: InputFormat, levels: u8) -> SimplePipeline`. Yêu cầu `levels >= 2`. `input.len()` phải bằng `width * 3` (Rgb8) hoặc `width` (Gray8), nếu không sẽ panic.
  - `brimage::color::{rgb_to_cmyk(r: u8, g: u8, b: u8) -> [u8; 4], ink_curve(ink: u8) -> u8, INK_GAMMA: f32, GCR: f32}`
  - `brimage::dither::Diffuser` với `new(width, levels)`, `process(&mut self, ink: &[u8])`, `output(&self) -> &[u8]`, `reset(&mut self)`.

- [ ] **Step 1: Tạo crate**

`crates/brimage/Cargo.toml`:
```toml
[package]
name = "brimage"
version.workspace = true
edition.workspace = true
license.workspace = true
```

`crates/brimage/src/lib.rs`:
```rust
//! Chuyển dòng RGB/Gray 8-bit thành các plane mực CMYK đã halftone.
#![forbid(unsafe_code)]

pub mod color;
pub mod dither;
mod pipeline;

pub use pipeline::{ColorPipeline, InputFormat, PlaneLine, SimplePipeline};
```

- [ ] **Step 2: Viết test (chưa có code)**

`crates/brimage/tests/pipeline.rs`:
```rust
use brimage::color::{ink_curve, rgb_to_cmyk};
use brimage::dither::Diffuser;
use brimage::{ColorPipeline, InputFormat, SimplePipeline};

#[test]
fn color_conversion_primaries() {
    assert_eq!(rgb_to_cmyk(255, 255, 255), [0, 0, 0, 0]);
    assert_eq!(rgb_to_cmyk(0, 0, 0), [0, 0, 0, 255]);
    assert_eq!(rgb_to_cmyk(0, 255, 255), [255, 0, 0, 0]);
    assert_eq!(rgb_to_cmyk(255, 0, 255), [0, 255, 0, 0]);
    assert_eq!(rgb_to_cmyk(255, 255, 0), [0, 0, 255, 0]);
    // Xám trung tính chỉ dùng K
    let [c, m, y, k] = rgb_to_cmyk(128, 128, 128);
    assert_eq!((c, m, y), (0, 0, 0));
    assert_eq!(k, ink_curve(127));
}

#[test]
fn ink_curve_endpoints_and_monotonic() {
    assert_eq!(ink_curve(0), 0);
    assert_eq!(ink_curve(255), 255);
    for v in 1..=255u8 {
        assert!(ink_curve(v) >= ink_curve(v - 1));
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
    let mut d = Diffuser::new(64, 2);
    assert_eq!(mean_level(&mut d, 0, 64, 20), 0.0);
    d.reset();
    assert_eq!(mean_level(&mut d, 255, 64, 20), 1.0);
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
fn pipeline_white_and_black_rgb() {
    let w = 32;
    let mut p = SimplePipeline::new(w, InputFormat::Rgb8, 2);
    let white = vec![255u8; w * 3];
    let line = p.process_line(&white);
    for plane in [line.c, line.m, line.y, line.k] {
        assert!(plane.iter().all(|&q| q == 0));
    }
    let black = vec![0u8; w * 3];
    let line = p.process_line(&black);
    assert!(line.k.iter().all(|&q| q == 1));
    for plane in [line.c, line.m, line.y] {
        assert!(plane.iter().all(|&q| q == 0));
    }
}

#[test]
fn pipeline_cyan_only_uses_cyan() {
    let w = 16;
    let mut p = SimplePipeline::new(w, InputFormat::Rgb8, 2);
    let cyan: Vec<u8> = (0..w).flat_map(|_| [0u8, 255, 255]).collect();
    let line = p.process_line(&cyan);
    assert!(line.c.iter().all(|&q| q == 1));
    for plane in [line.m, line.y, line.k] {
        assert!(plane.iter().all(|&q| q == 0));
    }
}

#[test]
fn pipeline_gray_uses_only_k_with_expected_density() {
    let (w, h) = (200, 200);
    let mut p = SimplePipeline::new(w, InputFormat::Gray8, 2);
    let gray = vec![128u8; w];
    let mut k_sum = 0u64;
    for _ in 0..h {
        let line = p.process_line(&gray);
        for plane in [line.c, line.m, line.y] {
            assert!(plane.iter().all(|&q| q == 0));
        }
        k_sum += line.k.iter().map(|&q| q as u64).sum::<u64>();
    }
    let mean = k_sum as f64 / (w * h) as f64;
    let expected = ink_curve(127) as f64 / 255.0;
    assert!((mean - expected).abs() < 0.01, "mean = {mean}, expected = {expected}");
}

#[test]
#[should_panic]
fn pipeline_rejects_wrong_line_length() {
    let mut p = SimplePipeline::new(10, InputFormat::Rgb8, 2);
    p.process_line(&[0u8; 10]);
}
```

- [ ] **Step 3: Chạy test, xác nhận fail**

Run: `cargo test -p brimage`
Expected: lỗi biên dịch, vì chưa có các module `color`, `dither`, `pipeline`.

- [ ] **Step 4: Viết `color.rs`**

```rust
//! Chuyển màu đơn giản cho v1. Các hằng số được tinh chỉnh bằng in thử.

/// Số mũ của đường cong mực: lớn hơn 1 thì vùng trung tính nhạt hơn, bù cho hiện tượng loang giọt mực.
pub const INK_GAMMA: f32 = 1.4;
/// Tỷ lệ phần xám chung của C/M/Y được thay bằng K (1.0 = thay hoàn toàn).
pub const GCR: f32 = 1.0;

/// Lượng mực 0..=255 sau khi áp đường cong.
pub fn ink_curve(ink: u8) -> u8 {
    let x = ink as f32 / 255.0;
    (255.0 * x.powf(INK_GAMMA)).round() as u8
}

pub fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> [u8; 4] {
    let (c, m, y) = (255 - r, 255 - g, 255 - b);
    let k = (c.min(m).min(y) as f32 * GCR).round() as u8;
    [ink_curve(c - k), ink_curve(m - k), ink_curve(y - k), ink_curve(k)]
}
```

Lưu ý: test `color_conversion_primaries` yêu cầu `rgb_to_cmyk(128,128,128)[3] == ink_curve(127)`. Với `GCR = 1.0` thì `k = 127`, nên khớp. Nếu sau này đổi GCR, sửa test cho phù hợp.

- [ ] **Step 5: Viết `dither.rs`**

```rust
//! Floyd–Steinberg error diffusion cho một plane, nhiều mức.

pub struct Diffuser {
    levels: u8,
    /// Sai số tích luỹ, đơn vị 1/16 mức mực; có một ô đệm ở mỗi bên.
    cur: Vec<i32>,
    next: Vec<i32>,
    out: Vec<u8>,
}

impl Diffuser {
    pub fn new(width: usize, levels: u8) -> Self {
        assert!(levels >= 2, "levels phải >= 2");
        Self { levels, cur: vec![0; width + 2], next: vec![0; width + 2], out: vec![0; width] }
    }

    /// `ink`: lượng mực 0..=255 của mỗi pixel trong dòng.
    pub fn process(&mut self, ink: &[u8]) {
        assert_eq!(ink.len(), self.out.len());
        let max_q = (self.levels - 1) as i32;
        let step = 255 * 16 / max_q;
        for (x, &v) in ink.iter().enumerate() {
            let val = v as i32 * 16 + self.cur[x + 1];
            let q = ((val + step / 2).div_euclid(step)).clamp(0, max_q);
            let e = val - q * step;
            self.out[x] = q as u8;
            self.cur[x + 2] += e * 7 / 16;
            self.next[x] += e * 3 / 16;
            self.next[x + 1] += e * 5 / 16;
            self.next[x + 2] += e / 16;
        }
        std::mem::swap(&mut self.cur, &mut self.next);
        self.next.fill(0);
    }

    pub fn output(&self) -> &[u8] {
        &self.out
    }

    pub fn reset(&mut self) {
        self.cur.fill(0);
        self.next.fill(0);
    }
}
```

- [ ] **Step 6: Viết `pipeline.rs`**

```rust
use crate::color::{ink_curve, rgb_to_cmyk};
use crate::dither::Diffuser;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    Rgb8,
    Gray8,
}

/// Một dòng đã halftone. Mỗi phần tử là mức giọt mực 0..levels-1.
pub struct PlaneLine<'a> {
    pub c: &'a [u8],
    pub m: &'a [u8],
    pub y: &'a [u8],
    pub k: &'a [u8],
}

pub trait ColorPipeline {
    fn process_line(&mut self, input: &[u8]) -> PlaneLine<'_>;
    fn reset_page(&mut self);
}

pub struct SimplePipeline {
    width: usize,
    format: InputFormat,
    /// Thứ tự: C, M, Y, K.
    diff: [Diffuser; 4],
    ink: [Vec<u8>; 4],
    zero: Vec<u8>,
}

impl SimplePipeline {
    pub fn new(width: usize, format: InputFormat, levels: u8) -> Self {
        Self {
            width,
            format,
            diff: std::array::from_fn(|_| Diffuser::new(width, levels)),
            ink: std::array::from_fn(|_| vec![0; width]),
            zero: vec![0; width],
        }
    }
}

impl ColorPipeline for SimplePipeline {
    fn process_line(&mut self, input: &[u8]) -> PlaneLine<'_> {
        match self.format {
            InputFormat::Rgb8 => {
                assert_eq!(input.len(), self.width * 3, "độ dài dòng RGB sai");
                for (x, px) in input.chunks_exact(3).enumerate() {
                    let cmyk = rgb_to_cmyk(px[0], px[1], px[2]);
                    for (plane, v) in self.ink.iter_mut().zip(cmyk) {
                        plane[x] = v;
                    }
                }
                for (d, ink) in self.diff.iter_mut().zip(&self.ink) {
                    d.process(ink);
                }
                PlaneLine {
                    c: self.diff[0].output(),
                    m: self.diff[1].output(),
                    y: self.diff[2].output(),
                    k: self.diff[3].output(),
                }
            }
            InputFormat::Gray8 => {
                assert_eq!(input.len(), self.width, "độ dài dòng Gray sai");
                for (k, &g) in self.ink[3].iter_mut().zip(input) {
                    *k = ink_curve(255 - g);
                }
                self.diff[3].process(&self.ink[3]);
                PlaneLine { c: &self.zero, m: &self.zero, y: &self.zero, k: self.diff[3].output() }
            }
        }
    }

    fn reset_page(&mut self) {
        for d in &mut self.diff {
            d.reset();
        }
    }
}
```

- [ ] **Step 7: Chạy test, xác nhận pass**

Run: `cargo test -p brimage`
Expected: `9 passed`.

Run: `cargo clippy -p brimage -- -D warnings`
Expected: không có cảnh báo.

- [ ] **Step 8: Chạy toàn bộ workspace và commit**

Run: `cargo test --workspace`
Expected: mọi test pass (4 + 10 + 9 = 23).

```bash
git add crates/brimage Cargo.lock
git commit -m "feat(brimage): pipeline màu đơn giản và Floyd–Steinberg nhiều mức"
```

---

## Sau kế hoạch này: Kế hoạch 2

Viết sau khi Task 3 xong, dựa trên `docs/protocol.md`. Dự kiến gồm:

1. `brcmd`: `JobEncoder` (đệm đầu, header job/trang, bỏ dòng trắng, dữ liệu raster, nén, kết thúc). Test giống từng byte với file golden `white-*` và `hline-*`.
2. `brdump`: giải mã mọi file golden thành lệnh và ảnh plane.
3. Điều chỉnh `brimage` nếu giao thức cần (số mức giọt, mono composite).
4. `rastertobrt700w`: đọc CUPS Raster trang đầy đủ, cắt theo vùng in (A4: bỏ 75 px mỗi bên trái/trên, lấy 4808×6868), chạy pipeline, mã hoá. Xử lý SIGTERM.
5. Golden test end-to-end: đưa cùng ảnh PPM qua lõi Rust, so header/lệnh từng byte và mật độ từng plane.
6. PPD, `install.sh`, `uninstall.sh`, `docs/testing.md`, rồi in thật qua `socket://<ip>:9100`.
