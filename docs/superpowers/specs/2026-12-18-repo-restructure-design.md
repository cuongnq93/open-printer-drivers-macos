# Tái cấu trúc repo cho nhiều driver: thiết kế

Ngày: 2026-12-18. Repo: `open-printer-drivers-macos`. Trạng thái: chờ duyệt.

## 1. Mục tiêu

- Repo hiện được dựng quanh một máy (Brother DCP-T700W). Tái cấu trúc để thêm máy khác chỉ cần thêm một thư mục trong `drivers/`.
- Phần dùng chung (đọc CUPS Raster, halftone, sinh trang thử, script cài) nằm một chỗ.
- Chưa biết máy tiếp theo là gì, nên chỉ tổng quát hoá những phần chắc chắn dùng chung (nguyên tắc YAGNI). Golden harness và công cụ debug giao thức vẫn nằm trong thư mục của từng driver.

Không nằm trong phạm vi:
- Thay đổi hành vi in. Luồng lệnh xuất ra phải giống từng byte trước và sau khi tái cấu trúc.
- Hiệu chỉnh màu, xem ghi chú ở mục 7.

## 2. Bố cục mới

```
Cargo.toml                    members = ["crates/*", "tools/*", "drivers/*/crates/*"]
README.md                     tổng quan dự án, bảng máy được hỗ trợ
crates/
  cups-raster/                giữ nguyên
  halftone/                   đổi tên từ brimage
tools/
  mkpage/                     giữ nguyên
scripts/
  install.sh                  sudo scripts/install.sh <driver> <ip> [queue]
  uninstall.sh                sudo scripts/uninstall.sh <driver> [queue]
drivers/
  brother-dcpt700w/
    README.md                 máy, khổ giấy, chế độ, trạng thái
    crates/
      protocol/               crate dcpt700w-protocol (đổi tên từ brcmd)
      filter/                 crate rastertobrt700w (giữ tên crate và binary)
      brdump/                 crate brdump (chuyển từ tools/)
    macos/
      OpenT700W.ppd
      install.conf
    golden/                   Dockerfile, run.sh, gen-in-container.sh, probe/, in/ và out/ (bị ignore)
    docs/
      protocol.md             chuyển từ docs/
      testing.md              chuyển từ docs/
docs/
  adding-a-driver.md          MỚI: các bước thêm một máy
  superpowers/                giữ nguyên lịch sử spec và kế hoạch, không sửa nội dung cũ
```

Mọi thao tác dời file dùng `git mv`, để lịch sử của từng file vẫn theo được.

## 3. Tên crate và đường dẫn phụ thuộc

| Cũ | Mới | Tên package |
|---|---|---|
| `crates/brimage` | `crates/halftone` | `halftone` |
| `crates/brcmd` | `drivers/brother-dcpt700w/crates/protocol` | `dcpt700w-protocol` (tên lib trong code: `dcpt700w_protocol`) |
| `crates/rastertobrt700w` | `drivers/brother-dcpt700w/crates/filter` | `rastertobrt700w` |
| `tools/brdump` | `drivers/brother-dcpt700w/crates/brdump` | `brdump` |

- Mọi `use brimage::…` đổi thành `use halftone::…`, và mọi `use brcmd::…` đổi thành `use dcpt700w_protocol::…`. Không đổi tên kiểu hay hàm nào.
- Đường dẫn `path = …` trong các `Cargo.toml` đổi theo vị trí mới.

## 4. Workspace

- `members = ["crates/*", "tools/*", "drivers/*/crates/*"]`.
- Crate của mỗi driver nằm trong `drivers/<driver>/crates/`. Cargo đòi mọi thư mục khớp glob phải là crate, và `exclude` không nhận glob (đã thử: glob `drivers/*/*` kèm `exclude = ["drivers/*/macos"]` vẫn lỗi). Thư mục con `crates/` cho phép `macos/`, `golden/`, `docs/` nằm cạnh mà không cần khai báo gì thêm.
- Ràng buộc với driver mới: mọi crate đặt trong `drivers/<driver>/crates/`, mọi thứ khác nằm ngoài thư mục đó. `docs/adding-a-driver.md` nói rõ điều đó.

## 5. Thông số riêng của máy trong `halftone`

- `INK_GAMMA`, `INK_LIMIT` và `GCR` hiện là hằng số trong `brimage::color`. Ta chuyển chúng thành:
  ```rust
  pub struct InkConfig { pub gamma: f32, pub limit: u8, pub gcr: f32 }
  ```
- Các chỗ dùng đổi theo:
  - `SimplePipeline::new(width, format, levels, ink: InkConfig)`;
  - `rgb_to_cmyk` và `ink_curve` nhận `&InkConfig`, hoặc trở thành method của một bảng tra dựng từ `InkConfig`.
- Bảng tra 256 phần tử được dựng một lần cho mỗi pipeline. Không còn bảng `OnceLock` toàn cục, vì giá trị phụ thuộc cấu hình.
- Filter T700W định nghĩa `const INK: InkConfig = InkConfig { gamma: 1.4, limit: 242, gcr: 1.0 }`, đúng giá trị hiện tại, nên kết quả in giữ nguyên từng byte.
- Test của `halftone` dùng một cấu hình test có giá trị trên. Các khẳng định giữ nguyên ý nghĩa.

## 6. Cài đặt trên macOS

- File `drivers/<driver>/macos/install.conf` là biến shell, được script cài đọc bằng `.` (source):
  ```sh
  FILTER_CRATE=rastertobrt700w     # cargo build --release -p $FILTER_CRATE
  FILTER_BIN=rastertobrt700w       # tên binary trong target/release
  PPD=OpenT700W.ppd                # file trong cùng thư mục macos/
  DEFAULT_QUEUE=DCP_T700W
  ```
- Thư mục cài đặt chung cho cả dự án: `/Library/Printers/OpenPrinterDrivers/Filter/<FILTER_BIN>`, thay cho `/Library/Printers/OpenT700W/Filter/`.
  - Dòng `*cupsFilter2` trong PPD đổi theo.
  - PPD vẫn nằm ở `/Library/Printers/PPDs/Contents/Resources/<PPD>`.
- `scripts/install.sh <driver> <ip> [queue]`:
  - Cần root. `<driver>` phải là tên một thư mục trong `drivers/` có `macos/install.conf`; tên khác bị từ chối kèm danh sách các driver có sẵn.
  - Script không tự build. Như hiện nay, nó đòi binary đã có sẵn trong `target/release` và báo lệnh build nếu thiếu, vì chạy `cargo` dưới `sudo` sẽ tạo file của root trong `target/`.
  - Các phần còn lại giữ nguyên hành vi đã review:
    - chỉ đặt chủ sở hữu và quyền cho thư mục riêng của dự án, không đụng thư mục PPD của hệ thống;
    - `lpadmin … -o printer-error-policy=abort-job`;
    - `-o printer-is-shared=false`.
- `scripts/uninstall.sh <driver> [queue]`:
  - Gỡ hàng đợi, rồi xoá filter và PPD của driver đó.
  - Thư mục `/Library/Printers/OpenPrinterDrivers` chỉ bị xoá khi đã trống.
- Máy của người dùng hiện đã cài bản cũ, gồm hàng đợi `DCP_T700W` và filter ở `/Library/Printers/OpenT700W`.
  - `scripts/install.sh` chạy lại `lpadmin` với PPD mới, nên hàng đợi tự trỏ sang đường dẫn mới.
  - Thư mục cũ `/Library/Printers/OpenT700W` sẽ được xoá bởi một đoạn dọn dẹp nhỏ trong `install.sh`. Đoạn này chỉ xoá đúng thư mục đó, và chỉ khi nó tồn tại.

## 7. Golden harness và tài liệu

- `golden/` chuyển nguyên vào `drivers/brother-dcpt700w/golden/`. Đường dẫn trong `run.sh`, `Dockerfile` (`COPY`), `.dockerignore` và golden test của crate protocol đổi theo.
  - Docker build context vẫn là gốc repo, vì `Dockerfile` cần các gói `.deb` mà người dùng đặt ở gốc repo.
  - Image giữ tên `t700w-golden`.
- `.gitignore` chuyển sang dạng không phụ thuộc vị trí:
  - `**/golden/out/`, `**/golden/in/`, `**/golden/probe/in*/`, `**/golden/probe/out*/`;
  - giữ `*.deb`, `*.tar.gz`, `*.BCM`, `brheadpara*.bin` ở mọi nơi.
- `docs/protocol.md` và `docs/testing.md` chuyển vào thư mục `docs/` của driver. Lệnh và đường dẫn trong `testing.md`, `golden/probe/README.md` và `README.md` gốc được cập nhật.
- Các spec và kế hoạch cũ trong `docs/superpowers/` là bản ghi lịch sử, giữ nguyên, không sửa đường dẫn.
- `docs/adding-a-driver.md` hướng dẫn thêm một máy: tạo `drivers/<hãng>-<model>/` với `crates/` (ít nhất một crate filter), `macos/` (PPD và `install.conf`), `README.md`; tuỳ chọn thêm `golden/` và `docs/`; quy ước tên thư mục ở mục 4; cách chạy test và cài.
- Ghi chú về màu: lần thử hiệu chỉnh đường cong mực theo từng kênh (nhánh `fix/ink-curves`) bị bỏ, vì bản in nhạt hơn hẳn bản gốc và iPrint. Lỗi sắc màu trên bản in thử là do máy in, vì iPrint cũng bị. Tái cấu trúc giữ nguyên đường cong hiện tại.

## 8. Kiểm chứng

Tái cấu trúc không đổi hành vi, nên tiêu chí là mọi thứ chạy như trước:
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` và `cargo test --workspace` đều sạch, với đủ 73 test như trước.
- Golden test của `dcpt700w-protocol` với `--ignored` vẫn khớp 48/48 file, sau khi `golden/out` được dời sang vị trí mới.
- `cupstestppd -I filters` trên PPD mới báo PASS.
- Test macOS `cupsfilter` (ignored) vẫn qua.
- Đầu ra filter trên trang test màu (`~/Downloads/printer-test-page-color-a4-portrait.pdf` qua `cupsfilter`) giống từng byte với đầu ra của `main` trước khi tái cấu trúc.
- `sh -n` cho cả hai script. Script cài thật do người dùng chạy (cần `sudo`), sau đó in lại một trang.
