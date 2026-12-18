# Đầu vào cho Kế hoạch 2 (rút từ review Kế hoạch 1)

Nguồn: review từng task và review tổng thể nhánh `phase0-foundation` (9244ab7..f747d6f).

## 1. Cần quyết với người dùng trước khi viết Kế hoạch 2: sửa spec

Spec hiện giả định in theo từng dòng 600×600 dpi. `docs/protocol.md` cho thấy máy in nhận các hàng **600×300 dpi**, mỗi pixel 5 mức (0–4). Ở chế độ Color, các hàng gom thành dải 204 hàng và in bằng 3 pass cố định. Ở chế độ Mono, mỗi pass 209 hàng, vị trí pass phụ thuộc nội dung. Các điểm cần quyết:

- **(a) Giảm độ phân giải dọc 2:1 làm ở đâu.** Có hai cách. Cách thứ nhất: PPD yêu cầu `HWResolution [600 300]` để cgpdftoraster tạo raster đúng lưới. Cách thứ hai: filter tự gộp từng cặp dòng **trước** khi halftone. Không được halftone ở 600 dpi rồi bỏ bớt dòng. Quyết định này mâu thuẫn với quy tắc "không co giãn ảnh" ở spec §7, nên spec §7 phải sửa theo.
- **(b)** `JobEncoder::write_line` nhận một hàng in ở 300 dpi. Encoder tự giữ bộ đệm dải (Color) và phần nhìn trước (lookahead) ≥ 209 hàng (Mono).
- **(c)** Kích thước trang lấy từ `paperinfij2`: A4 4808×6868, Letter 4952×6452. W phải chẵn. Filter cắt hoặc độn raster cho khớp, không dùng thẳng `cupsHeight`.
- **(d)** Cho phép encoder luôn phát `D 00` ở đầu pass màu (protocol §6.4, §13.1).

## 2. Kiểm thử

- Test encoder dựa trên oracle: giải mã từng file golden thành plane, mã hoá lại bằng `brcmd`, rồi so từng byte với file gốc. Khi so phải **che (hoặc chép lại từ golden) byte `D` của mỗi pass màu**, vì filter gốc phát `D FF` ở mọi pass slot A của `grayramp-*-Color`. Logic tham chiếu nằm ở `golden/probe/verify_all.py`.
- Test toàn pipeline:
  - Phần đệm, header và lệnh bắt đầu/kết thúc job phải khớp từng byte.
  - Lịch `F` của Color phải khớp chính xác.
  - Mật độ mực so theo từng ô.
  - Vị trí pass Mono chỉ so lỏng, vì nó phụ thuộc nội dung.
- Chụp một file raster thật do cgpdftoraster của macOS tạo, commit làm fixture. Dùng nó để xác nhận phiên bản raster (v2 hay v3; v1 hiện bị từ chối) và các offset 284 (`ImagingBoundingBox`) và 340 (`NumCopies`).
- `golden/run.sh`:
  - thêm `pipefail` hoặc ghi ra file tạm trước khi gzip;
  - xoá `golden/out/*.prn` cũ trước khi chạy.
- Checklist in thật (`docs/testing.md`):
  - so `grayramp-A4-Color` in bằng `D 00` với bản in từ đầu ra của filter gốc;
  - kiểm trường hợp biên Mono `last_y0 + 418 == H`.
- Thêm `cargo fmt --check` vào bước kiểm tra của mỗi task.

## 3. `brimage`

- Thêm test cho `levels = 5`, là giá trị duy nhất v1 dùng: hai đầu cực trị, mật độ, `reset_page`. Thêm chuỗi `expected` cho các test `#[should_panic]`.
- Cho `Diffuser` nhận bảng giá trị mực theo từng mức thay vì chia đều các mức. Thêm giới hạn mực: filter gốc in vùng đen đặc chủ yếu ở mức 4, khoảng 21% ở mức 3, và một điểm đơn lẻ ở mức 3.
- Thay `powf` trong `ink_curve` bằng bảng tra 256 phần tử.
- Halftone ở lưới hàng 300 dpi. Có thể quét kiểu serpentine ở giai đoạn chất lượng.

## 4. `cups-raster`

- Filter phải bọc stdin bằng `BufReader`, vì reader đọc byte điều khiển v2 từng byte một.
- Giới hạn width/height trong `validate` (ví dụ ≤ 20000 px) trước khi cấp phát. Kiểm `bits_per_color == 8`.
- `PageHeader::parse` nên trả lỗi `Corrupt` hoặc đổi thành `pub(crate)`. Hiện nó panic nếu slice sai độ dài.
- Bỏ cấp phát `vec![0u8; bpp]` trong vòng lặp nén v2.
- Nếu sau này gặp luồng `RaSt` thì xử lý như v3. Nhiều khả năng CUPS ≥ 1.2 dùng header 1796 byte cho mọi sync word.

## 5. Workspace

- Thêm `rust-version = "1.88"` vào `[workspace.package]`, vì code dùng `is_multiple_of` (1.87) và `as_chunks` (1.88).
