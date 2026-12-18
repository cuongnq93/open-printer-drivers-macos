# Tái cấu trúc repo cho nhiều driver: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Đổi bố cục repo thành `crates/` dùng chung, `drivers/<driver>/` riêng cho từng máy và `scripts/` cài đặt dùng chung. Hành vi in giữ nguyên từng byte.

**Architecture:**
- `brimage` đổi tên thành `halftone`; thông số mực đưa ra một `InkConfig` do filter truyền vào.
- Crate riêng của DCP-T700W chuyển vào `drivers/brother-dcpt700w/crates/`: `brcmd` đổi thành `dcpt700w-protocol`, filter và `brdump` giữ tên.
- `golden/`, `macos/` và tài liệu giao thức chuyển vào thư mục driver.
- Script cài đặt dùng chung đọc `install.conf` của từng driver.

**Tech Stack:** Rust ≥ 1.88, Cargo workspace, POSIX sh, CUPS trên macOS.

**Spec:** `docs/superpowers/specs/2026-12-18-repo-restructure-design.md`

## Global Constraints

- **Không đổi hành vi.** Đầu ra filter trên raster chuẩn (mục "Kiểm tra byte" bên dưới) phải giống từng byte với đầu ra của `main` trước khi tái cấu trúc.
- **Dời file bằng `git mv`** (thư mục bị ignore thì dùng `mv`). Không xoá rồi tạo lại file đã có.
- **Không sửa nội dung cũ trong `docs/superpowers/`**, kể cả đường dẫn; đó là bản ghi lịch sử.
- Không dùng `unsafe`, không dùng FFI; mọi crate có `#![forbid(unsafe_code)]`. Crate thư viện chỉ dùng `std`; chỉ filter được dùng `signal-hook`. GPL-2.0-or-later; `rust-version` 1.88.
- **Không commit file của Brother:** `*.deb`, `*.tar.gz`, `*.BCM`, `brheadpara*.bin`, và mọi `golden/in`, `golden/out`, `golden/probe/in*`, `golden/probe/out*` ở bất kỳ đâu.
- **Không chạy script cài hay gỡ**, không `sudo`, không `lpadmin`.
- Mỗi task kết thúc với `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` và `cargo test --workspace` đều sạch. Tổng số test giữ nguyên 73.
- Mỗi commit kết thúc bằng một dòng trống rồi `Co-Authored-By: Claude <Model> 5.5 <noreply@anthropic.com>`, ghi đúng model.
- Rust: chạy `source "$HOME/.cargo/env"` trước lệnh `cargo`.
- macOS dùng BSD `sed` (không hiểu `\b`); thay thế có ranh giới từ thì dùng `perl -pi -e`.

## Kiểm tra byte (dùng ở Task 1, 2, 4)

Controller đã lưu raster chuẩn và đầu ra chuẩn của `main` (trước tái cấu trúc) vào `$BASE=/private/tmp/claude-501/s/765153257540/scratchpad/restructure-baseline`:

- `rgb.ras` và `gray.ras`: trang test màu A4, tạo bằng `cupsfilter` với `ColorModel=RGB` và `ColorModel=Gray`;
- `rgb.prn` và `gray.prn`: đầu ra của filter trên `main`.

Lệnh kiểm tra:
```sh
BASE=/private/tmp/claude-501/s/765153257540/scratchpad/restructure-baseline
cargo build -q --release -p rastertobrt700w
for m in rgb gray; do
  ./target/release/rastertobrt700w 1 u t 1 "" "$BASE/$m.ras" 2>/dev/null | cmp - "$BASE/$m.prn" && echo "$m: giống"
done
```
Expected: in ra `rgb: giống` và `gray: giống`.

## Cấu trúc file đích

```
Cargo.toml                          members = ["crates/*", "tools/*", "drivers/*/crates/*"]
crates/cups-raster/                 giữ nguyên
crates/halftone/                    từ crates/brimage
tools/mkpage/                       giữ nguyên
scripts/common.sh, install.sh, uninstall.sh                    MỚI (Task 3)
drivers/brother-dcpt700w/
  README.md                                                    MỚI (Task 4)
  crates/protocol/                  từ crates/brcmd (package dcpt700w-protocol)
  crates/filter/                    từ crates/rastertobrt700w
  crates/brdump/                    từ tools/brdump
  macos/OpenT700W.ppd               từ macos/
  macos/install.conf                                           MỚI (Task 3)
  golden/                           từ golden/ (gồm probe/; in/ và out/ bị ignore)
  docs/protocol.md, docs/testing.md từ docs/
docs/adding-a-driver.md                                        MỚI (Task 4)
```

---

### Task 1: `brimage` thành `halftone`, kèm `InkConfig`

**Files:**
- Move: `crates/brimage` → `crates/halftone`
- Modify: `crates/halftone/Cargo.toml`, `crates/halftone/src/color.rs`, `crates/halftone/src/pipeline.rs`, `crates/halftone/src/lib.rs` (chỉ doc nếu cần), `crates/halftone/tests/pipeline.rs`
- Modify: `crates/rastertobrt700w/Cargo.toml`, `crates/rastertobrt700w/src/lib.rs`, `crates/rastertobrt700w/src/setup.rs`

**Interfaces:**
- Produces:
  - `halftone::color::InkConfig { pub gamma: f32, pub limit: u8, pub gcr: f32 }`, derive `Debug, Clone, Copy, PartialEq`;
  - `halftone::color::InkCurve::new(InkConfig)`, với các method `apply(&self, ink: u8) -> u8` và `rgb_to_cmyk(&self, r: u8, g: u8, b: u8) -> [u8; 4]`;
  - `halftone::SimplePipeline::new(width: usize, format: InputFormat, levels: u8, ink: InkConfig)`;
  - `rastertobrt700w::INK: InkConfig = InkConfig { gamma: 1.4, limit: 242, gcr: 1.0 }`.
- Bỏ: `INK_GAMMA`, `INK_LIMIT`, `GCR` và các hàm tự do `ink_curve`, `rgb_to_cmyk`.

- [ ] **Step 1: Dời và đổi tên crate**

```bash
git mv crates/brimage crates/halftone
sed -i '' 's/^name = "brimage"/name = "halftone"/' crates/halftone/Cargo.toml
sed -i '' 's|^brimage = { path = "../brimage" }|halftone = { path = "../halftone" }|' crates/rastertobrt700w/Cargo.toml
perl -pi -e 's/\bbrimage\b/halftone/g' crates/rastertobrt700w/src/lib.rs crates/rastertobrt700w/src/setup.rs crates/halftone/tests/pipeline.rs
```

- [ ] **Step 2: Viết lại test cho API mới (chưa sửa code)**

Trong `crates/halftone/tests/pipeline.rs`:
1. Thay 3 dòng `use` đầu file bằng:
   ```rust
   use halftone::color::{InkConfig, InkCurve};
   use halftone::dither::Diffuser;
   use halftone::{ColorPipeline, InputFormat, SimplePipeline};

   /// Thông số của DCP-T700W, dùng làm cấu hình test.
   const INK: InkConfig = InkConfig { gamma: 1.4, limit: 242, gcr: 1.0 };
   const INK_LIMIT: u8 = INK.limit;

   fn curve() -> InkCurve {
       InkCurve::new(INK)
   }
   ```
2. Thay mọi `rgb_to_cmyk(` bằng `curve().rgb_to_cmyk(`.
3. Thay mọi `ink_curve(` bằng `curve().apply(`.
4. Thay mọi `SimplePipeline::new(<a>, <b>, 5)` bằng `SimplePipeline::new(<a>, <b>, 5, INK)`, dùng: `sed -i '' '/SimplePipeline::new/s/, 5)/, 5, INK)/' crates/halftone/tests/pipeline.rs` (chỉ dòng có `SimplePipeline::new`; `Diffuser::new(200, 5)` phải giữ nguyên). Sau đó kiểm bằng `grep -n "SimplePipeline::new" crates/halftone/tests/pipeline.rs`: mọi dòng phải kết thúc bằng `, 5, INK);`.

Mọi khẳng định giữ nguyên. Thêm một test:
```rust
#[test]
fn ink_curve_follows_config() {
    let lighter = InkCurve::new(InkConfig { gamma: 1.0, limit: 100, gcr: 1.0 });
    assert_eq!(lighter.apply(255), 100);
    assert_eq!(lighter.apply(0), 0);
    assert_eq!(curve().apply(255), 242);
    // gcr = 0: không thay xám chung bằng K
    let no_gcr = InkCurve::new(InkConfig { gcr: 0.0, ..INK });
    let [c, m, y, k] = no_gcr.rgb_to_cmyk(0, 0, 0);
    assert_eq!((c, m, y, k), (242, 242, 242, 0));
}
```

Run: `cargo test -p halftone`
Expected: lỗi biên dịch, vì chưa có `InkConfig`, `InkCurve`.

- [ ] **Step 3: Thay `crates/halftone/src/color.rs`**

```rust
//! Chuyển màu RGB → CMYK và đường cong mực. Thông số riêng của từng máy in do driver truyền vào.

/// Thông số mực của một máy in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InkConfig {
    /// Số mũ của đường cong mực: lớn hơn 1 thì vùng trung tính nhạt hơn, bù loang giọt mực.
    pub gamma: f32,
    /// Lượng mực tối đa của một plane (0..=255).
    pub limit: u8,
    /// Tỷ lệ phần xám chung của C/M/Y được thay bằng K (1.0 = thay hoàn toàn).
    pub gcr: f32,
}

/// Đường cong mực dựng sẵn thành bảng tra 256 phần tử từ một `InkConfig`.
#[derive(Debug, Clone)]
pub struct InkCurve {
    table: [u8; 256],
    gcr: f32,
}

impl InkCurve {
    pub fn new(cfg: InkConfig) -> Self {
        let table = std::array::from_fn(|i| {
            let x = i as f32 / 255.0;
            (cfg.limit as f32 * x.powf(cfg.gamma)).round() as u8
        });
        Self { table, gcr: cfg.gcr }
    }

    /// Lượng mực 0..=limit sau khi áp đường cong.
    pub fn apply(&self, ink: u8) -> u8 {
        self.table[ink as usize]
    }

    pub fn rgb_to_cmyk(&self, r: u8, g: u8, b: u8) -> [u8; 4] {
        let (c, m, y) = (255 - r, 255 - g, 255 - b);
        let k = (c.min(m).min(y) as f32 * self.gcr).round() as u8;
        [
            self.apply(c - k),
            self.apply(m - k),
            self.apply(y - k),
            self.apply(k),
        ]
    }
}
```

- [ ] **Step 4: Sửa `crates/halftone/src/pipeline.rs`**

- `use crate::color::{ink_curve, rgb_to_cmyk};` → `use crate::color::{InkConfig, InkCurve};`
- Thêm field `curve: InkCurve,` vào struct `SimplePipeline`, ngay sau `format: InputFormat,`.
- Hàm `new` thành `pub fn new(width: usize, format: InputFormat, levels: u8, ink: InkConfig) -> Self`, và thêm `curve: InkCurve::new(ink),` vào phần khởi tạo.
- `let cmyk = rgb_to_cmyk(px[0], px[1], px[2]);` → `let cmyk = self.curve.rgb_to_cmyk(px[0], px[1], px[2]);`
- `*k = ink_curve(255 - g);` → `*k = self.curve.apply(255 - g);`

  Lưu ý: vòng lặp này mượn `self.ink[3]` dạng mutable trong khi gọi `self.curve`. Nếu borrow checker báo lỗi, tách thành `let curve = &self.curve;` trước vòng lặp.

- [ ] **Step 5: Truyền `InkConfig` từ filter**

Trong `crates/rastertobrt700w/src/lib.rs`, ngay sau `pub const LEVELS: u8 = 5;`, thêm:
```rust
/// Thông số mực của DCP-T700W (giá trị tinh chỉnh bằng in thử, spec §12.5).
pub const INK: halftone::color::InkConfig = halftone::color::InkConfig {
    gamma: 1.4,
    limit: 242,
    gcr: 1.0,
};
```
Rồi đổi `SimplePipeline::new(width, setup.format, LEVELS)` thành `SimplePipeline::new(width, setup.format, LEVELS, INK)`.

- [ ] **Step 6: Kiểm tra**

Run: `cargo fmt --all && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
Expected: sạch; tổng 74 test (73 cũ cộng `ink_curve_follows_config`).

Chạy "Kiểm tra byte". Expected: `rgb: giống`, `gray: giống`.

Run: `grep -rn "brimage" --include=*.rs --include=*.toml . | grep -v "^./target"`
Expected: không có kết quả.

- [ ] **Step 7: Commit**

```bash
git add -A crates Cargo.lock
git commit -m "refactor: brimage → halftone, thông số mực thành InkConfig do driver truyền vào"
```

---

### Task 2: Dời phần riêng của DCP-T700W vào `drivers/brother-dcpt700w/`

**Files:**
- Move: `crates/brcmd` → `drivers/brother-dcpt700w/crates/protocol`; `crates/rastertobrt700w` → `drivers/brother-dcpt700w/crates/filter`; `tools/brdump` → `drivers/brother-dcpt700w/crates/brdump`
- Move: `golden/` → `drivers/brother-dcpt700w/golden/`; `macos/OpenT700W.ppd` → `drivers/brother-dcpt700w/macos/OpenT700W.ppd`; `docs/protocol.md`, `docs/testing.md` → `drivers/brother-dcpt700w/docs/`
- Modify: `Cargo.toml`, các `Cargo.toml` đã dời, file `.rs` dùng `brcmd`, `drivers/brother-dcpt700w/golden/{run.sh,Dockerfile}`, `.dockerignore`, `.gitignore`, `drivers/brother-dcpt700w/crates/filter/tests/macos_cupsfilter.rs`, `drivers/brother-dcpt700w/crates/protocol/tests/golden.rs`

**Interfaces:**
- Produces: package `dcpt700w-protocol` (crate `dcpt700w_protocol`), với API giống hệt `brcmd`. Package `rastertobrt700w` và `brdump` giữ tên.
- `macos/install.sh` và `macos/uninstall.sh` **chưa** dời ở task này; Task 3 thay chúng.

- [ ] **Step 1: Dời thư mục**

```bash
D=drivers/brother-dcpt700w
mkdir -p $D/crates $D/macos $D/docs
git mv crates/brcmd $D/crates/protocol
git mv crates/rastertobrt700w $D/crates/filter
git mv tools/brdump $D/crates/brdump
git mv golden $D/golden
git mv macos/OpenT700W.ppd $D/macos/OpenT700W.ppd
git mv docs/protocol.md $D/docs/protocol.md
git mv docs/testing.md $D/docs/testing.md
```

`git mv golden …` dời cả thư mục trên đĩa, nên các thư mục bị ignore (`golden/out`, `golden/in`, `golden/probe/in*`, `golden/probe/out*`) cũng đi theo. Kiểm tra: `ls $D/golden/out/*.prn | wc -l` phải ra `48`, và `ls golden 2>/dev/null` không còn gì. Nếu `golden/` cũ còn sót thư mục bị ignore, dời nốt bằng `mv`.

- [ ] **Step 2: Workspace và `Cargo.toml`**

`Cargo.toml` (gốc): `members = ["crates/*", "tools/*"]` → `members = ["crates/*", "tools/*", "drivers/*/crates/*"]`.

Trong `drivers/brother-dcpt700w/crates/protocol/Cargo.toml`, đổi `name = "brcmd"` → `name = "dcpt700w-protocol"`.

Trong `drivers/brother-dcpt700w/crates/filter/Cargo.toml`, phần `[dependencies]`:
```toml
dcpt700w-protocol = { path = "../protocol" }
halftone = { path = "../../../../crates/halftone" }
cups-raster = { path = "../../../../crates/cups-raster" }
signal-hook = "0.3"
```

Trong `drivers/brother-dcpt700w/crates/brdump/Cargo.toml`, phần `[dependencies]`:
```toml
dcpt700w-protocol = { path = "../protocol" }
```

- [ ] **Step 3: Đổi tên crate trong code**

```bash
find drivers/brother-dcpt700w/crates -name '*.rs' -exec perl -pi -e 's/\bbrcmd\b/dcpt700w_protocol/g' {} +
```

Sau đó sửa tay hai chỗ:
- Trong `crates/protocol/tests/golden.rs`, sửa chuỗi `ignore` thành `#[ignore = "cần golden/out (golden/run.sh của driver). Chạy: cargo test --release -p dcpt700w-protocol --test golden -- --ignored"]`. Đường dẫn `join("../../golden/out")` giữ nguyên, vì nó giờ trỏ đúng `drivers/brother-dcpt700w/golden/out`.
- Trong `crates/filter/tests/macos_cupsfilter.rs`:
  - `let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");` → `let driver = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");`
  - `root.join("macos/OpenT700W.ppd")` → `driver.join("macos/OpenT700W.ppd")`
  - Nếu biến `root` còn dùng ở chỗ khác thì đổi theo.

Run: `grep -rn "brcmd" --include=*.rs --include=*.toml . | grep -v "^./target"`
Expected: không còn kết quả. Comment cũng được đổi; nếu sed làm một comment sai nghĩa thì sửa tay cho đúng.

- [ ] **Step 4: Golden harness**

`drivers/brother-dcpt700w/golden/run.sh`: thay 4 dòng đầu sau `set -eu` (gồm `ROOT=…`, `IN=…`, `OUT=…`) bằng:
```sh
DRIVER=$(cd "$(dirname "$0")/.." && pwd)
ROOT=$(cd "$DRIVER/../.." && pwd)
IN="$DRIVER/golden/in"
OUT="$DRIVER/golden/out"
```
Thay `-f "$ROOT/golden/Dockerfile"` bằng `-f "$DRIVER/golden/Dockerfile"`. Build context vẫn là `"$ROOT"`, vì `Dockerfile` cần file `.deb` ở gốc repo. Các dòng khác giữ nguyên.

`drivers/brother-dcpt700w/golden/Dockerfile`: `COPY golden/gen-in-container.sh /usr/local/bin/gen` → `COPY drivers/brother-dcpt700w/golden/gen-in-container.sh /usr/local/bin/gen`.

`.dockerignore` (gốc) có nội dung mới:
```
target
**/golden/out
**/golden/in
**/golden/probe/in*
**/golden/probe/out*
.git
```

`.gitignore` (gốc) có nội dung mới:
```
# Gói gốc của Brother: không commit
*.deb
*.tar.gz
*.BCM
brheadpara*.bin

# Đầu vào/đầu ra golden tạo từ filter gốc, ở mọi driver
**/golden/in/
**/golden/out/
**/golden/probe/in*/
**/golden/probe/out*/

# Rust
/target/
.DS_Store
```

Kiểm tra:
- `sh -n drivers/brother-dcpt700w/golden/run.sh` không có output.
- `git status --porcelain --ignored | grep -E 'golden/(in|out)'` chỉ cho các dòng `!!` (bị ignore), không có dòng `??`.
- `git check-ignore drivers/brother-dcpt700w/golden/out/white-A4-Color.prn` in ra đường dẫn.

Có Docker (OrbStack) thì kiểm thêm: `docker build -q --platform linux/386 -f drivers/brother-dcpt700w/golden/Dockerfile -t t700w-golden . >/dev/null && echo BUILD_OK`. Không chạy cả `run.sh`, vì mất khoảng 5 phút và ghi đè `golden/out`.

- [ ] **Step 5: Kiểm tra**

Run: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
Expected: sạch, 74 test.

Run: `cargo test --release -p dcpt700w-protocol --test golden -- --ignored`
Expected: `1 passed`, tức 48/48 file khớp.

Run: `cargo test -p rastertobrt700w --test macos_cupsfilter -- --ignored`
Expected: `1 passed`.

Chạy "Kiểm tra byte". Expected: `rgb: giống`, `gray: giống`.

Run: `cupstestppd -I filters drivers/brother-dcpt700w/macos/OpenT700W.ppd`
Expected: `PASS`.

- [ ] **Step 6: Commit**

```bash
git add -A
git status --short | grep -Ei '\.deb|\.tar|\.BCM|brheadpara|golden/(in|out)/' && echo "DỪNG: có file cấm" || true
git commit -m "refactor: dời phần riêng của DCP-T700W vào drivers/brother-dcpt700w, brcmd → dcpt700w-protocol"
```
Nếu dòng `grep` in ra `DỪNG` thì không commit; báo BLOCKED.

---

### Task 3: Script cài đặt dùng chung và `install.conf`

**Files:**
- Create: `scripts/common.sh`, `scripts/install.sh`, `scripts/uninstall.sh`, `drivers/brother-dcpt700w/macos/install.conf`
- Delete: `macos/install.sh`, `macos/uninstall.sh` (bằng `git rm`; thư mục `macos/` gốc biến mất)
- Modify: `drivers/brother-dcpt700w/macos/OpenT700W.ppd` (dòng `*cupsFilter2`)

**Interfaces:**
- Produces:
  - `sudo scripts/install.sh <driver> <ip> [queue]`;
  - `sudo scripts/uninstall.sh <driver> [queue]`.
  - Biến của `install.conf`: `FILTER_CRATE`, `FILTER_BIN`, `PPD`, `DEFAULT_QUEUE`.
  - Filter được cài vào `/Library/Printers/OpenPrinterDrivers/Filter/<FILTER_BIN>`.

- [ ] **Step 1: `drivers/brother-dcpt700w/macos/install.conf`**

```sh
# Cấu hình cài đặt của driver brother-dcpt700w (đọc bởi scripts/install.sh, scripts/uninstall.sh).
FILTER_CRATE=rastertobrt700w
FILTER_BIN=rastertobrt700w
PPD=OpenT700W.ppd
DEFAULT_QUEUE=DCP_T700W
```

- [ ] **Step 2: Sửa PPD**

Trong `drivers/brother-dcpt700w/macos/OpenT700W.ppd`, đổi `/Library/Printers/OpenT700W/Filter/rastertobrt700w` thành `/Library/Printers/OpenPrinterDrivers/Filter/rastertobrt700w`; chỉ dòng `*cupsFilter2` có chuỗi này.

Run: `cupstestppd -I filters drivers/brother-dcpt700w/macos/OpenT700W.ppd`
Expected: `PASS`.

- [ ] **Step 3: `scripts/common.sh`**

```sh
# Hàm dùng chung cho install.sh và uninstall.sh. Được source, không chạy trực tiếp.
# Đặt: ROOT (gốc repo) trước khi source.
FILTER_DIR=/Library/Printers/OpenPrinterDrivers/Filter
PPD_DIR=/Library/Printers/PPDs/Contents/Resources

list_drivers() {
  for conf in "$ROOT"/drivers/*/macos/install.conf; do
    [ -f "$conf" ] && basename "$(dirname "$(dirname "$conf")")"
  done | tr '\n' ' '
}

# load_driver <tên-script> <driver>: kiểm tên driver rồi source install.conf của nó.
load_driver() {
  case $2 in
    "" | */* | .*) conf= ;;
    *) conf="$ROOT/drivers/$2/macos/install.conf" ;;
  esac
  if [ -z "$conf" ] || [ ! -f "$conf" ]; then
    echo "$1: không có driver '$2' (có: $(list_drivers))" >&2
    exit 1
  fi
  # shellcheck disable=SC1090
  . "$conf"
  DRIVER_DIR="$ROOT/drivers/$2"
}

require_root() {
  [ "$(id -u)" -eq 0 ] || { echo "$1: cần chạy bằng sudo" >&2; exit 1; }
}
```

- [ ] **Step 4: `scripts/install.sh`**

```sh
#!/bin/sh
# Cài một driver của dự án.
# Dùng:  cargo build --release -p <FILTER_CRATE>     (user thường, không sudo)
#        sudo scripts/install.sh <driver> <ip-máy-in> [tên-hàng-đợi]
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/scripts/common.sh"

load_driver install.sh "${1:-}"
IP=${2:?"install.sh: thiếu địa chỉ IP máy in"}
QUEUE=${3:-$DEFAULT_QUEUE}
BIN="$ROOT/target/release/$FILTER_BIN"
[ -x "$BIN" ] || { echo "install.sh: chưa build — chạy 'cargo build --release -p $FILTER_CRATE' trước" >&2; exit 1; }
require_root install.sh

install -d -o root -g wheel -m 755 /Library/Printers/OpenPrinterDrivers "$FILTER_DIR"
mkdir -p "$PPD_DIR"
install -o root -g wheel -m 755 "$BIN" "$FILTER_DIR/$FILTER_BIN"
install -o root -g wheel -m 644 "$DRIVER_DIR/macos/$PPD" "$PPD_DIR/$PPD"
lpadmin -p "$QUEUE" -E -v "socket://$IP:9100" -P "$PPD_DIR/$PPD" \
  -o printer-is-shared=false -o printer-error-policy=abort-job

# Bản cài trước khi tái cấu trúc repo (filter ở /Library/Printers/OpenT700W).
if [ -d /Library/Printers/OpenT700W ]; then
  rm -rf /Library/Printers/OpenT700W
  echo "Đã xoá bản cài cũ /Library/Printers/OpenT700W"
fi
echo "Đã cài $1: hàng đợi $QUEUE → socket://$IP:9100"
```

- [ ] **Step 5: `scripts/uninstall.sh`**

```sh
#!/bin/sh
# Gỡ một driver của dự án. Dùng: sudo scripts/uninstall.sh <driver> [tên-hàng-đợi]
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/scripts/common.sh"

load_driver uninstall.sh "${1:-}"
QUEUE=${2:-$DEFAULT_QUEUE}
require_root uninstall.sh

lpadmin -x "$QUEUE" 2>/dev/null || echo "uninstall.sh: không có hàng đợi $QUEUE (bỏ qua)"
rm -f "$FILTER_DIR/$FILTER_BIN" "$PPD_DIR/$PPD"
rmdir "$FILTER_DIR" /Library/Printers/OpenPrinterDrivers 2>/dev/null || true
echo "Đã gỡ $1"
```

- [ ] **Step 6: Xoá script cũ và kiểm tra**

```bash
git rm -q macos/install.sh macos/uninstall.sh
chmod +x scripts/install.sh scripts/uninstall.sh
sh -n scripts/common.sh && sh -n scripts/install.sh && sh -n scripts/uninstall.sh
```
Expected: không có output.

Kiểm tra phần chạy được mà không cần `sudo` (tên driver được kiểm trước quyền root):
```bash
scripts/install.sh nope 1.2.3.4; echo "exit=$?"
scripts/install.sh ../etc 1.2.3.4; echo "exit=$?"
scripts/install.sh; echo "exit=$?"
scripts/install.sh brother-dcpt700w; echo "exit=$?"
```
Expected:
- 3 lệnh đầu in `install.sh: không có driver '…' (có: brother-dcpt700w )` và `exit=1`.
- Lệnh thứ 4 in `install.sh: thiếu địa chỉ IP máy in` và có exit khác 0.

Nếu có `shellcheck` thì chạy `shellcheck scripts/*.sh` và sửa mọi cảnh báo.

**Không** chạy script với IP hợp lệ, vì bước sau đó cần `sudo`.

- [ ] **Step 7: Commit**

Chạy `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` (vẫn 74 test), rồi:
```bash
git add -A scripts drivers/brother-dcpt700w/macos macos
git commit -m "feat(scripts): script cài/gỡ dùng chung đọc install.conf của từng driver"
```

---

### Task 4: Tài liệu và kiểm chứng cuối

**Files:**
- Create: `drivers/brother-dcpt700w/README.md`, `docs/adding-a-driver.md`
- Modify: `README.md`, `drivers/brother-dcpt700w/docs/testing.md`, `drivers/brother-dcpt700w/docs/protocol.md`, `drivers/brother-dcpt700w/golden/probe/README.md`, `drivers/brother-dcpt700w/crates/filter/src/setup.rs` (nếu comment trỏ tới spec là đường dẫn tương đối thì để nguyên)

**Interfaces:** chỉ có tài liệu.

- [ ] **Step 1: Cập nhật lệnh và đường dẫn trong tài liệu của driver**

Trong `drivers/brother-dcpt700w/docs/testing.md`, `drivers/brother-dcpt700w/docs/protocol.md` và `drivers/brother-dcpt700w/golden/probe/README.md`, mọi lệnh phải chạy được từ **gốc repo**:
- `golden/…` → `drivers/brother-dcpt700w/golden/…`. Riêng lệnh `cd golden/probe` trong probe README đổi thành `cd drivers/brother-dcpt700w/golden/probe`.
- `macos/OpenT700W.ppd` → `drivers/brother-dcpt700w/macos/OpenT700W.ppd`.
- `sudo macos/install.sh <ip>` → `sudo scripts/install.sh brother-dcpt700w <ip>`; `sudo macos/uninstall.sh` → `sudo scripts/uninstall.sh brother-dcpt700w`.
- `-p brcmd` → `-p dcpt700w-protocol`.
- `docs/protocol.md` → `drivers/brother-dcpt700w/docs/protocol.md`, khi được nhắc như đường dẫn.

Kiểm tra: `grep -nE '(^|[ `(])(golden/|macos/)' drivers/brother-dcpt700w/docs/*.md drivers/brother-dcpt700w/golden/probe/README.md`. Mỗi dòng còn lại phải là đường dẫn đầy đủ bắt đầu bằng `drivers/brother-dcpt700w/`, hoặc là đường dẫn trong container (`/in`, `/out`).

- [ ] **Step 2: `drivers/brother-dcpt700w/README.md`**

Viết bằng tiếng Anh, cùng giọng với `README.md` gốc, gồm:
- tiêu đề `Brother DCP-T700W`;
- bảng: kết nối `socket://<ip>:9100`; giấy A4 và Letter, giấy thường; chế độ màu và xám; trạng thái "In thật được; sắc màu chưa kiểm chứng trên máy có đầu phun sạch" (viết bằng tiếng Anh);
- bảng 5 thư mục (`crates/protocol`, `crates/filter`, `crates/brdump`, `macos/`, `golden/`, `docs/`) mỗi thư mục một dòng mô tả;
- lệnh build, cài, in: `cargo build --release -p rastertobrt700w`, `sudo scripts/install.sh brother-dcpt700w <printer-ip>`, `lp -d DCP_T700W -o ColorModel=RGB file.pdf`;
- liên kết tới `docs/protocol.md` và `docs/testing.md` của driver (ghi rõ hai file viết bằng tiếng Việt).

- [ ] **Step 3: `docs/adding-a-driver.md`**

Viết bằng tiếng Anh, gồm:
1. Bố cục bắt buộc:
   ```
   drivers/<vendor>-<model>/
     README.md
     crates/            every Rust crate of this driver, and nothing else
       filter/          CUPS filter binary (required)
       ...              protocol encoder, debug tools (optional)
     macos/
       <Name>.ppd       *cupsFilter2 points at /Library/Printers/OpenPrinterDrivers/Filter/<FILTER_BIN>
       install.conf     FILTER_CRATE, FILTER_BIN, PPD, DEFAULT_QUEUE
     golden/            optional: harness that runs the vendor's filter for reference output
     docs/              optional: protocol notes, testing checklist
   ```
2. Lý do crate phải nằm trong `crates/`: workspace glob là `drivers/*/crates/*`, và Cargo đòi mọi thư mục khớp glob phải là crate.
3. Dùng `cups-raster` để đọc raster, và `halftone` với một `InkConfig` riêng của máy. Hằng số riêng của máy đặt trong driver, không đặt trong `crates/`.
4. Ràng buộc: không `unsafe`, không FFI, GPL-2.0-or-later, không commit file của hãng (danh sách như `.gitignore`), mọi `golden/in|out` đều bị ignore.
5. Cách kiểm tra:
   - `cargo test --workspace`;
   - `cupstestppd -I filters drivers/<driver>/macos/<Name>.ppd`;
   - `scripts/install.sh <driver> <ip>` (cần `sudo`).

- [ ] **Step 4: `README.md` gốc**

- Mở đầu và mục "Supported printers" giữ ý; thêm cột liên kết tới `drivers/brother-dcpt700w/README.md`.
- Mục "How it works (DCP-T700W)" giữ nguyên sơ đồ luồng.
- Thay bảng cấu trúc bằng:
  - `crates/` (thư viện dùng chung: `cups-raster`, `halftone`);
  - `tools/mkpage`;
  - `drivers/<driver>/` (mọi thứ riêng của một máy);
  - `scripts/` (cài và gỡ);
  - `docs/adding-a-driver.md`.
- Bỏ câu "The repository layout will change …".
- Lệnh cài đổi thành `sudo scripts/install.sh brother-dcpt700w <printer-ip>`, lệnh gỡ thành `sudo scripts/uninstall.sh brother-dcpt700w`.
- Liên kết `docs/testing.md` đổi thành `drivers/brother-dcpt700w/docs/testing.md`.

- [ ] **Step 5: Kiểm chứng cuối**

```bash
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cargo test --release -p dcpt700w-protocol --test golden -- --ignored
cargo test -p rastertobrt700w --test macos_cupsfilter -- --ignored
cupstestppd -I filters drivers/brother-dcpt700w/macos/OpenT700W.ppd
```
Expected: tất cả sạch hoặc qua; 74 test; golden `1 passed`; PPD `PASS`.

Chạy "Kiểm tra byte". Expected: `rgb: giống`, `gray: giống`.

Kiểm liên kết Markdown tương đối trong `README.md`, `docs/adding-a-driver.md`, `drivers/brother-dcpt700w/README.md`:
```bash
for f in README.md docs/adding-a-driver.md drivers/brother-dcpt700w/README.md; do
  d=$(dirname "$f")
  grep -oE '\]\([^)#]+\)' "$f" | sed 's/^](//; s/)$//' | grep -v '^http' | while read -r l; do
    [ -e "$d/$l" ] || echo "LIÊN KẾT HỎNG: $f → $l"
  done
done
```
Expected: không in ra gì.

- [ ] **Step 6: Commit**

```bash
git add -A README.md docs/adding-a-driver.md drivers/brother-dcpt700w
git commit -m "docs: README theo cấu trúc mới, README của driver, hướng dẫn thêm driver"
```
