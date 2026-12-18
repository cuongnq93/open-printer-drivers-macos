# Driver Rust native cho Brother DCP-T700W trên macOS (Apple Silicon)

- Ngày: 2026-12-18
- Phạm vi spec: Giai đoạn 0 (giải mã giao thức) và Giai đoạn 1 (v1 in được)
- Trạng thái: đã duyệt; sửa đổi sau giai đoạn 0 ở mục 12 (mục 12 thay thế các phần mâu thuẫn ở mục 3, 4, 5, 7)

## 1. Bối cảnh

Brother chỉ phát hành driver Linux i386 cho DCP-T700W:

- `dcpt700w_cupswrapper_GPL_source_3.0.2-0.tar.gz`: mã nguồn GPL của lớp vỏ CUPS (PPD, script `cupswrapperdcpt700w`, `brcupsconfig.c`).
- `dcpt700wlpr-3.0.2-0.i386.deb`: chứa `brdcpt700wfilter`, một ELF 32-bit i386 đã strip, đóng nguồn. Đây là phần lõi: chuyển màu bằng các bảng `inf/lut/BRPRI14*.BCM` (nén định dạng riêng "Compressed by Brother"), halftone, rồi đóng gói lệnh raster cho máy in.
- `dcpt700wcupswrapper-3.0.2-0.i386.deb`: bản build của lớp vỏ CUPS.

Apple Silicon không chạy được `brdcpt700wfilter`. Rosetta không chạy ELF Linux và không chạy code 32-bit. Vì vậy port nghĩa là dịch ngược filter, rồi viết lại thành CUPS filter Rust native arm64.

Cấu hình mặc định của filter gốc (`inf/brdcpt700wrc`, PPD): `PlainNormal`, 600 dpi, halftone `Diffusion`, màu `Vivid`.

## 2. Mục tiêu và phạm vi

### Mục tiêu

- Một CUPS filter viết bằng Rust, chạy native trên macOS arm64.
- Mã nguồn mở, không phụ thuộc binary của Brother lúc in.
- In được qua Wi-Fi (`socket://<ip>:9100`).

### Trong phạm vi v1

- Khổ giấy A4 và Letter, có lề (vùng in theo PPD gốc: A4 `9 9 586 833`, Letter `9 9 603 783`).
- Giấy thường, một chế độ chất lượng, tương đương `PlainNormal` 600 dpi.
- In màu và đen trắng (`BRMonoColor`: `Color` / `Mono`).

### Ngoài phạm vi v1

Ba nhóm việc sau để giai đoạn sau, mỗi giai đoạn có spec riêng:

- Các chế độ chất lượng khác, giấy ảnh và giấy mờ, in tràn lề, khổ ảnh nhỏ (A6, 4x6, 5x8, L, 2L, Hagaki).
- Các option màu (Natural/None, Color Enhancement, Brightness…), duplex thủ công, in hai chiều.
- Kết nối USB và tính năng scan.

## 3. Kiến trúc

### Luồng in

```
App → PDF → cgpdftoraster (macOS) → CUPS Raster
    → rastertobrt700w (Rust, arm64) → luồng lệnh Brother → socket://<ip>:9100
```

macOS tự chuyển PDF sang CUPS Raster. Filter không cần Ghostscript, a2ps hay script shell.

### Cargo workspace

| Crate | Loại | Nhiệm vụ | Phụ thuộc |
|---|---|---|---|
| `cups-raster` | lib | Đọc luồng CUPS Raster v3 từ `Read`: header trang và từng dòng pixel. Viết bằng Rust thuần theo tài liệu công khai của CUPS, không dùng FFI libcups. | không |
| `brcmd` | lib | Tầng giao thức: header job/trang, nén dòng, kết thúc trang/job. Thuần logic, ghi vào `Write`, không tự làm I/O. | không |
| `brimage` | lib | Tầng xử lý ảnh: trait `ColorPipeline` (dòng RGB/Gray → các plane CMYK đã halftone). v1 có `SimplePipeline`. | không |
| `rastertobrt700w` | bin | CUPS filter: đọc argv/option, ghép ba crate trên, ghi ra stdout. | 3 crate trên |
| `brdump` | bin (dev) | Giải mã file `.prn` thành dạng đọc được (lệnh, thông số trang, xuất ảnh PNG cho từng plane). | `brcmd` |

Ranh giới: `brcmd` không biết gì về màu, `brimage` không biết gì về giao thức. Nhờ vậy giai đoạn 2 thay pipeline ảnh mà không đụng tới tầng giao thức.

### Giao diện chính (phác thảo)

```rust
// brimage
pub struct PlaneLine<'a> { pub c: &'a [u8], pub m: &'a [u8], pub y: &'a [u8], pub k: &'a [u8] }

pub trait ColorPipeline {
    /// Nhận một dòng 8-bit (RGB hoặc Gray), trả về một dòng các plane đã halftone.
    /// Pipeline giữ trạng thái giữa các dòng (sai số khuếch tán).
    fn process_line(&mut self, input: &[u8]) -> PlaneLine<'_>;
    fn reset_page(&mut self);
}

// brcmd
pub struct PageSettings { /* khổ giấy, độ phân giải, màu/mono... điền sau giai đoạn 0 */ }

pub struct JobEncoder<W: Write> { /* ... */ }
impl<W: Write> JobEncoder<W> {
    pub fn begin_job(&mut self) -> io::Result<()>;
    pub fn begin_page(&mut self, s: &PageSettings) -> io::Result<()>;
    pub fn write_line(&mut self, planes: &PlaneLine) -> io::Result<()>;
    pub fn end_page(&mut self) -> io::Result<()>;
    pub fn end_job(&mut self) -> io::Result<()>;
}
```

Định dạng plane (số bit mỗi pixel, thứ tự kênh, kiểu nén) là tham số lấy từ kết quả giai đoạn 0. Spec không đặt cứng các giá trị này.

## 4. Pipeline ảnh v1 (`SimplePipeline`)

- Xử lý theo luồng từng dòng, không giữ cả trang trong RAM.
- RGB → CMY: `c = 255 - r`, tương tự cho M và Y. Áp một đường cong gamma đơn giản.
- Tách nền đen (GCR): `k = min(c, m, y)` nhân với hệ số GCR, rồi trừ phần đó khỏi C, M, Y.
- Halftone bằng Floyd–Steinberg error diffusion, chạy riêng trên từng plane. Số mức đầu ra theo số bit/pixel của giao thức.
- Chế độ Mono: Gray → chỉ dùng K. Nếu giai đoạn 0 cho thấy filter gốc in mono bằng cách trộn thêm màu (composite) thì làm theo filter gốc.
- Các hệ số (gamma, GCR) là hằng số đặt tên rõ ràng, tinh chỉnh bằng in thử.

## 5. PPD và cài đặt trên macOS

### PPD `brother_dcpt700w_rust.ppd`

Sửa từ PPD GPL gốc:

- `*cupsFilter2: "application/vnd.cups-raster application/vnd.brother-t700w 0 /Library/Printers/OpenT700W/Filter/rastertobrt700w"`
- `PageSize`, `PageRegion`, `ImageableArea`, `PaperDimension`: chỉ giữ A4 và Letter.
- `BRMonoColor Color`: `<</cupsColorSpace 1 /cupsBitsPerColor 8 /HWResolution [600 600]>>setpagedevice` (RGB).
- `BRMonoColor Mono`: `<</cupsColorSpace 0 /cupsBitsPerColor 8 /HWResolution [600 600]>>setpagedevice` (Gray).
- Bỏ các option còn lại.

### Cài đặt

- `/usr/libexec/cups/filter` bị SIP khóa, nên filter đặt ở `/Library/Printers/OpenT700W/Filter/rastertobrt700w`.
- PPD đặt ở `/Library/Printers/PPDs/Contents/Resources/`.
- Filter thuộc quyền `root:wheel`, mode `755`. CUPS từ chối filter mà người khác có quyền ghi.
- Binary được ký ad-hoc (linker Rust trên arm64 tự làm việc này).
- Thêm máy in bằng: `lpadmin -p DCP_T700W -E -v socket://<ip>:9100 -P <ppd>`.
- Có script `install.sh` và `uninstall.sh`.

## 6. Giai đoạn 0: giải mã giao thức

### Môi trường giả lập

- `golden/Dockerfile`: image `--platform linux/386` (Debian), cài hai gói `.deb` của người dùng (lấy từ thư mục gốc dự án, không commit). Cài thêm Ghostscript để tạo đầu vào.
- `golden/run.sh`: với mỗi trang thử và mỗi cấu hình (màu/mono, A4/Letter), sinh file rc tương ứng, chạy `psconvertij2 | brdcpt700wfilter -pi … -rc …`, lưu `golden/out/<tên>.prn`.

### Bộ trang thử (PostScript tự viết)

Trang trắng, toàn đen, toàn C, M, Y, toàn R/G/B, dải xám 0→255, một điểm đơn lẻ ở vị trí đã biết, một hình chữ nhật ở góc. Mỗi trang chạy với A4/Letter × màu/mono.

### Phương pháp

1. Dùng diff giữa các `.prn` để tách phần header cố định, phần phụ thuộc khổ giấy hoặc chế độ màu, và phần dữ liệu raster.
2. Từ trang có một điểm và trang hình chữ nhật, suy ra cách đánh địa chỉ dòng/cột, thứ tự plane, số bit/pixel và kiểu nén.
3. Chỉ mở Ghidra để đọc đúng hàm liên quan khi đầu ra không đủ để kết luận (ví dụ kiểu nén lạ).
4. Ghi kết quả vào `docs/protocol.md`. `brdump` hiện thực đúng tài liệu này và phải giải mã được toàn bộ file golden.

### Tiêu chí hoàn thành giai đoạn 0

- `docs/protocol.md` mô tả đủ mọi byte trong các file golden v1.
- `brdump` giải mã mọi file golden thành ảnh plane khớp với trang thử.

## 7. Xử lý lỗi

- Theo quy ước CUPS filter: thông báo ra stderr với tiền tố `ERROR:`, `INFO:`, `DEBUG:`. Thoát `0` khi in thành công, `1` khi lỗi.
- Raster sai định dạng (sync word lạ, header hỏng, thiếu dòng): báo lỗi rõ và dừng trước khi gửi dữ liệu trang dở dang.
- Khổ giấy, độ phân giải, không gian màu hoặc số bit ngoài phạm vi v1: từ chối và nêu rõ giá trị nhận được. Không tự co giãn ảnh.
- Nhận SIGTERM khi đang in: gửi lệnh kết thúc trang và kết thúc job rồi thoát, để máy in không treo.
- Không dùng `unsafe`, không dùng FFI.

## 8. Kiểm thử

1. **Unit test** (`cargo test`):
   - `cups-raster`: đọc các file raster nhỏ tự sinh, kể cả file hỏng.
   - `brcmd`: nén rồi giải nén dòng phải ra đúng dữ liệu cũ. Header khớp các giá trị trong `docs/protocol.md`.
   - `brimage`: trắng ra không giọt mực, đen ra K đầy, mật độ giọt trung bình xấp xỉ mức xám đầu vào.
2. **Golden test** (`cargo test --features golden`, cần đã chạy `golden/run.sh`):
   - Header và lệnh: giống từng byte với file golden.
   - Dữ liệu raster ở v1: giải nén rồi so mật độ từng plane theo ô, cho phép sai số.
   - Tự bỏ qua nếu chưa có file golden.
3. **In thật** (checklist thủ công trong `docs/testing.md`): A4 và Letter × màu và mono. Kiểm tra lề và căn chỉnh, kênh màu không lệch, máy in không báo lỗi, hủy job giữa chừng không làm treo máy.

## 9. Pháp lý và dữ liệu của Brother

- Dịch ngược chỉ nhằm mục đích tương thích (interoperability).
- Không commit vào repo: các gói `.deb`, binary của Brother, các file `.BCM`, `brheadpara*.bin`, file golden `.prn`. `.gitignore` chặn các file này.
- Ở giai đoạn 2, nếu cần các bảng `.BCM`, driver sẽ đọc chúng từ gói `.deb` người dùng tự tải về, không đóng gói kèm.
- Phần sửa từ mã GPL (PPD) giữ giấy phép GPL-2.0-or-later. Giấy phép cho phần code Rust sẽ chốt khi khởi tạo workspace, mặc định GPL-2.0-or-later cho đồng nhất.

## 10. Lộ trình

| Giai đoạn | Nội dung | Kết quả |
|---|---|---|
| 0 | Cài toolchain (rustup, Docker/Colima/OrbStack). Môi trường giả lập, bộ golden, `docs/protocol.md`, `brdump` | Hiểu định dạng lệnh |
| 1 (v1) | `cups-raster`, `brcmd`, `SimplePipeline`, `rastertobrt700w`, PPD, script cài đặt | In được A4/Letter, màu và mono qua Wi-Fi |
| 2 | Giải nén `.BCM`, halftone gốc, `BrotherLutPipeline` | Màu giống driver gốc, khớp từng byte |
| 3+ | Chế độ chất lượng, loại giấy, khổ ảnh, in tràn lề | Đủ tính năng như filter gốc |

Spec này chỉ bao giai đoạn 0 và 1.

## 11. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Giao thức dùng kiểu nén hoặc JPEG riêng (PPD có option `BRJpeg`) | Golden test chạy với `JpegPrinting` ở chế độ tắt nếu được. Nếu không, dùng Ghidra đọc riêng hàm đó. |
| Máy in cần header lấy từ `brheadpara*.bin` (nhúng trong filter) | Coi đây là dữ liệu hằng của giao thức, ghi lại trong `docs/protocol.md`. |
| qemu chạy filter i386 chậm hoặc lỗi | Dùng Lima/UTM VM x86 thay cho Docker. |
| Màu của `SimplePipeline` kém | Chấp nhận ở v1, xử lý ở giai đoạn 2. |

## 12. Sửa đổi sau giai đoạn 0 (2026-12-18)

Giai đoạn 0 cho thấy máy in không nhận raster theo từng dòng (xem `docs/protocol.md`). Mục này **thay thế** các phần mâu thuẫn ở mục 3, 4, 5 và 7. Người dùng đã duyệt điểm 12.1.

### 12.1 Độ phân giải raster: 600×300 dpi

- PPD yêu cầu `HWResolution [600 300]`. `cgpdftoraster` của macOS tự dựng ảnh 600 dpi ngang × 300 dpi dọc, nên filter không phải tự giảm độ phân giải.
- Mỗi dòng raster là một **hàng in** (cách nhau 1/300 inch). Hàng thứ `j` ứng với toạ độ `y = 2j` trong `docs/protocol.md`.
- Filter từ chối raster có độ phân giải khác `600×300`.

### 12.2 Hình học trang: lấy theo bảng của Brother

- Vùng in lấy theo `inf/paperinfij2` và `inf/ImagingArea` của Brother:
  - A4: rộng 4808 px, cao 6868 dòng 600 dpi, tức 3434 hàng in. Lề trái 9 pt, lề trên 9 pt.
  - Letter: rộng 4952 px, cao 6452 dòng, tức 3226 hàng in. Lề trái 9 pt, lề trên 9 pt.
- Khổ giấy nhận ra từ `PageSize` của header raster: 595×842 pt là A4, 612×792 pt là Letter, sai số ±1 pt. Khổ khác bị từ chối.
- Gốc raster lấy từ `cupsImagingBBox` của header (macOS `cgpdftoraster` chỉ gửi vùng in, quan sát ngày 2026-12-18: raster 4808x3433, bbox [9, 9, 586, 833]):
  - bbox toàn số 0 thì gốc raster là góc trang (0, 0) pt; ngược lại gốc là (bbox[0], khổ_cao − bbox[3]) pt;
  - số cột bỏ = 75 − ⌊gốc_x × 600 / 72⌋ và số hàng bỏ = 37 − ⌊gốc_y × 300 / 72⌋, không âm (lề trái 9 pt = 75 px, lề trên ⌊9 × 300 / 72⌋ = 37 hàng, lệch nửa hàng 300 dpi, tức khoảng 0,04 mm, chấp nhận được);
  - vì vậy raster trang đầy đủ bị cắt 75 px và 37 hàng, còn raster vùng in thì không bị cắt;
  - phần vùng in nằm ngoài raster được độn trắng.
- Quy tắc này thay cho câu "không tự co giãn ảnh" ở mục 7: filter vẫn không co giãn, chỉ cắt và độn.

### 12.3 Chế độ màu theo không gian màu raster

- Raster RGB 8-bit (`cupsColorSpace` 1 hoặc 19, `cupsBitsPerPixel` 24) là chế độ Color.
- Raster Gray 8-bit (`cupsColorSpace` 0 hoặc 18, `cupsBitsPerPixel` 8) là chế độ Mono: chỉ dùng mực K, không trộn màu.
- Không gian màu khác bị từ chối.

### 12.4 Encoder (`brcmd`)

- Input: mỗi hàng in gồm 4 plane C, M, Y, K. Mỗi plane có `W` phần tử, mỗi phần tử là mức giọt 0…4. Ở chế độ Mono chỉ dùng plane K.
- Encoder **giữ đệm một trang** dưới dạng hàng đã nén. Hàng toàn số 0 không tốn bộ nhớ. Trường hợp xấu nhất (A4 màu đặc) khoảng 37 MB.
  - Lý do: lịch pass Color cần 204 hàng phía trước, còn lịch Mono phụ thuộc nội dung (`docs/protocol.md` §9.3, §9.4). Đệm cả trang đơn giản hơn nhiều so với đệm theo dải, mà bộ nhớ vẫn chấp nhận được trên Mac.
  - Raster RGB đầu vào vẫn xử lý theo luồng từng dòng.
- Cờ `D` ở đầu pass màu luôn là `00` (`docs/protocol.md` §6.4). Vì vậy golden test so từng byte phải che byte `D`.
- Có thêm bộ giải mã (`brcmd::decode`), dùng cho `brdump` và cho test.

### 12.5 Pipeline ảnh

- `SimplePipeline` chạy với `levels = 5`.
- Thêm `INK_LIMIT` (hằng số, mặc định 242/255): lượng mực tối đa của một plane. Khi đó vùng đặc dùng xen mức 3 và 4, giống filter gốc (khoảng 80% mức 4). Mục đích là tránh thừa mực trên giấy thường.
- Đường cong mực dùng bảng tra 256 phần tử.

### 12.6 Hủy job (SIGTERM)

- Rust `std` không có API bắt tín hiệu. Spec cấm `unsafe` và FFI trong code của dự án, nên **riêng binary filter** được dùng crate `signal-hook` (API an toàn) để bắt SIGTERM.
- Khi nhận SIGTERM:
  - nếu đã bắt đầu job thì phát `1B 40` (kết thúc job) rồi thoát mã 0;
  - trang đang dựng dở thì bỏ, vì encoder chỉ ghi khi đã có đủ trang.

### 12.7 Kiểm chứng định dạng raster thật của macOS

- Không commit file raster mẫu, vì quá lớn.
- Thay vào đó có một test (`#[ignore]`, chỉ chạy trên macOS) gọi `cupsfilter` với PPD của dự án để tạo raster thật từ một PDF, đưa qua filter và kiểm tra kết quả.
- Phiên bản raster và các trường header quan sát được ghi lại trong `docs/testing.md`.
