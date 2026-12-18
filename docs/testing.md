# Kiểm thử OpenT700W

## 1. Test tự động

```sh
cargo test --workspace
cargo test --release -p brcmd --test golden -- --ignored      # cần chạy golden/run.sh trước
cargo test -p rastertobrt700w --test macos_cupsfilter -- --ignored --nocapture
```

Test cuối chỉ chạy trên macOS. Nó dùng `/usr/sbin/cupsfilter` với `macos/OpenT700W.ppd` để tạo raster thật, đưa qua filter rồi giải mã lại bằng `brcmd::decode`.

Kiểm PPD: `cupstestppd -I filters macos/OpenT700W.ppd` (kết quả `PASS`).

## 2. Raster thật của macOS (quan sát ngày 2026-12-18)

Raster là phiên bản **v3** (little-endian), không phải v2. Hai dòng stderr của test, chép nguyên văn:

```
RGB: V3 Little, HWResolution [600, 300], PageSize [595, 842], 4808x3433, 24 bpp, cupsColorSpace 1, ImagingBoundingBox [9, 9, 586, 833]
Gray: V3 Little, HWResolution [600, 300], PageSize [595, 842], 4808x3433, 8 bpp, cupsColorSpace 18, ImagingBoundingBox [9, 9, 586, 833]
```

macOS chỉ gửi vùng in (gốc raster ở 9 pt, 9 pt), nên filter lấy gốc từ `ImagingBoundingBox` và không cắt thêm; raster trang đầy đủ (bbox 0) vẫn bị cắt 75 px / 37 hàng.

Các lệnh `cupsfilter` đã chạy được (không cần `-e`, `--ppd` hay sudo):

```sh
/usr/sbin/cupsfilter -m application/pdf page.txt > page.pdf
/usr/sbin/cupsfilter -p macos/OpenT700W.ppd -m application/vnd.cups-raster \
    -o ColorModel=RGB -o PageSize=A4 page.pdf > out.ras      # Gray: -o ColorModel=Gray
```

## 3. Checklist in thật (việc của người dùng)

Điền kết quả vào chỗ "Kết quả".

1. [ ] Kiểm đường mạng và giao thức trước khi cài, gửi thẳng file golden:
   `nc -w 10 <ip> 9100 < golden/out/dot-A4-Mono.prn`.
   Máy in phải ra một trang có một chấm nhỏ ở góc trên trái.
   Lưu ý: `golden/out` do `golden/run.sh` sinh ra (cần Docker/OrbStack, khoảng 5 phút) và không nằm trong git.
   Kết quả: ______
2. [ ] Build và cài:
   - `cargo build --release -p rastertobrt700w`
   - `sudo macos/install.sh <ip>`
   - `lpstat -p DCP_T700W` phải báo `idle`.

   Kết quả: ______
3. [ ] In thử:
   - tạo PDF thử bằng `cupsfilter -m application/pdf` từ một file text;
   - `lp -d DCP_T700W -o PageSize=A4 -o ColorModel=RGB test.pdf`;
   - lặp lại với `ColorModel=Gray` và `PageSize=Letter`;
   - kiểm số bản: `lp -d DCP_T700W -n 2 test.pdf` phải in đúng 2 trang;
   - hàng đợi dùng `printer-error-policy=abort-job`: filter lỗi chỉ huỷ job, hàng đợi không bị dừng.

   Kết quả: ______
4. [ ] Kiểm bản in:
   - lề khoảng 3 mm, chữ không bị cắt;
   - đường thẳng không răng cưa hay lệch giữa các dải 204 hàng;
   - màu không lệch kênh;
   - máy in không báo lỗi.

   Kết quả: ______
5. [ ] Hủy job đang in bằng `cancel -a DCP_T700W`. Máy in phải đẩy trang ra và không treo; job sau vẫn in được.
   Kết quả: ______
6. [ ] Kiểm cờ `D` (protocol §6.4):
   - `cargo run -q --release -p brdump -- --reencode golden/out/grayramp-A4-Color.prn /tmp/grayramp-d00.prn`
   - in cả `golden/out/grayramp-A4-Color.prn` và `/tmp/grayramp-d00.prn` qua `nc`;
   - so vùng tối: có lem hay chậm hơn không.

   Kết quả: ______
7. [ ] Trường hợp biên Mono `last_y0 + 418 == H` (protocol §13.6): ghi "chưa kiểm" nếu không tạo được trang thử phù hợp.
   Kết quả: ______

## 4. Gỡ cài đặt

```sh
sudo macos/uninstall.sh
```
