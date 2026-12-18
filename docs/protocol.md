# Giao thức lệnh của Brother DCP-T700W (giải mã từ brdcpt700wfilter 3.0.2)

Bằng chứng: các file golden `golden/out/<pattern>-<paper>-<mode>.prn` (tạo bằng `golden/run.sh`).
Một số kết luận cần thêm ảnh thử ngoài bộ golden. Các ảnh này được mô tả ở Phụ lục A, có thể tạo lại và chạy qua cùng image Docker `t700w-golden`. Khi trích dẫn, chúng có tên dạng `probe:<tên>-A4-<mode>.prn`.

Quy ước trong tài liệu:

- Offset là offset tuyệt đối trong file, viết hex. `u16le`, `u32le` là số nguyên không dấu little-endian.
- `W` là chiều rộng ảnh vào tính bằng pixel, `H` là chiều cao (dòng 600 dpi). A4: `W=4808, H=6868`. Letter: `W=4952, H=6452` (theo `inf/paperinfij2`).
- "Dòng" là một dòng 600 dpi (1/600 inch) theo chiều dọc. "Hàng in" là một hàng của đầu phun, cách nhau 2 dòng (1/300 inch). Hàng in luôn nằm ở toạ độ dòng chẵn `y = 0, 2, 4, …, H-2`.
- Mọi kết luận về cú pháp đã được kiểm bằng parser ở Phụ lục B. Parser tách toàn bộ 48 file golden và 34 file probe theo đúng ngữ pháp dưới đây, không còn byte nào chưa giải thích được. Bộ sinh lại (re-generator) dựng lại từng file từ ảnh plane đã giải mã và khớp từng byte với file gốc, chỉ trừ cờ `D` được lấy từ file gốc (xem mục 6.4).

## 1. Cấu trúc tổng thể của một job

Đây **không** phải giao thức "gửi từng dòng raster". Filter điều khiển trực tiếp đầu phun theo từng lượt quét (pass). Mỗi pass gửi nguyên một khối hàng in ứng với các vòi phun, xen giữa là lệnh kéo giấy `F`.

Ngữ pháp (mọi byte của mọi file đều thuộc một luật dưới đây):

```
job        := PAD JOB_START page+ JOB_END
PAD        := 00 × 4608
JOB_START  := 1B 7C 01 00 0E  1B 40
page       := PAGE_START PAGE_HDR body 0C
PAGE_START := 1B 7C 01 00 0E
PAGE_HDR   := 50 byte, hằng theo (khổ giấy, chế độ màu), xem mục 3–4
body       := { FEED | PASS }*
FEED       := 'F'(46) u16le                       ; mục 5
PASS_mono  := INIT  GCOUNT×5   ENTRY×209          ; mục 6, 9
PASS_color := 'D'(44) u8  INIT  GCOUNT×20  ENTRY×840
INIT       := 'i'(69) 76 54 32 01
GCOUNT     := 'g'(67) u8 id  u8 level  u32le count
ENTRY      := 'Z'(5A)                              ; hàng trống
            | 'G'(47) u16le len  payload[len]      ; hàng có dữ liệu, nén (mục 8)
JOB_END    := 1B 40
```

Sau `PAGE_HDR` không có lệnh nào khác ngoài `F`, `D`, `i`, `g`, `Z`, `G` và byte kết trang `0C`. Không có lệnh chọn plane riêng: plane của một `ENTRY` được xác định bởi vị trí của nó trong pass (mục 6, 9).

Ví dụ đầy đủ, `hline-A4-Color.prn` (8504 byte):

| Offset | Nội dung |
|---|---|
| 0000–11FF | `PAD` (4608 byte 00) |
| 1200 | `1B 7C 01 00 0E 1B 40` (JOB_START) |
| 1207 | `1B 7C 01 00 0E` (PAGE_START) |
| 120C–123D | `PAGE_HDR` 50 byte |
| 123E, 1241 | `F E0 01` (480), `F 40 3D` (15680) |
| 1244 | `D 00` |
| 1246 | `i 76 54 32 01` |
| 124B–12D6 | 20 lệnh `g`, mọi count = 0 |
| 12D7 | 635 × `Z` |
| 1552 | `G 7E 0A` + 2686 byte payload, giải nén ra 2404 byte |
| 1FD3 | 204 × `Z` (tổng 635+1+204 = 840 entry) |
| 209F–2134 | 50 lệnh `F` (xem mục 9.3) |
| 2135 | `0C` |
| 2136 | `1B 40` |

Job nhiều trang: `probe:multi-A4-Color.prn` (ảnh vào gồm hai trang PPM: trang trắng rồi trang `dot`). Byte `0C` kết trang 1 nằm ở 12DA. Ngay sau đó, ở 12DB, là `1B 7C 01 00 0E` và nguyên `PAGE_HDR` của trang 2. File này đúng bằng `white-A4-Color.prn` bỏ 2 byte cuối (`1B 40`), nối với `dot-A4-Color.prn` tính từ offset 1207. Mono cũng vậy (`probe:multi-A4-Mono.prn`). Hai phép so sánh đều cho kết quả bằng nhau từng byte.

## 2. Phần đệm đầu job

- 4608 (0x1200) byte `00` ở offset 0000–11FF. Độ dài này cố định: giống nhau ở cả 48 file golden và 34 file probe, không phụ thuộc khổ giấy, chế độ màu hay nội dung. Phần đệm chỉ xuất hiện một lần mỗi job, không lặp lại ở trang sau (`probe:multi-A4-*.prn`).
- Ngay sau phần đệm, ở offset 1200, là `1B 7C 01 00 0E` rồi `1B 40` (ESC @, reset). Chuỗi `1B 7C 01 00 0E` có lẽ là `ESC |` + `u16le` độ dài = 1 + 1 byte tham số `0E`. Đây chỉ là suy đoán về tên gọi. Encoder chỉ cần phát nguyên văn chuỗi này.

## 3. Header job (trước trang đầu)

Phần thuộc riêng job chỉ có `PAD` + `1B 7C 01 00 0E 1B 40` (mục 2). Mọi thứ còn lại lặp lại ở đầu **mỗi trang**: `1B 7C 01 00 0E` rồi `PAGE_HDR` 50 byte (bằng chứng: `probe:multi-A4-Color.prn` offset 12DB). Vì vậy `PAGE_HDR` được mô tả cùng trang.

`PAGE_HDR` của `white-A4-Color.prn`, offset 120C–123D. Cột "Đổi theo" liệt kê các byte khác nhau giữa các cấu hình (mục 4). Cách tách lệnh dựa trên mẫu "chữ cái + tham số" và nhất quán với mọi file. Tên ở cột "Ý nghĩa" chưa được kiểm chứng, trừ những dòng ghi rõ "chắc chắn".

| Offset | Byte | Tách lệnh | Đổi theo | Ý nghĩa (suy đoán nếu không ghi rõ) |
|---|---|---|---|---|
| 120C | `52 02 01` | `R` 02 01 | — | bắt đầu header trang |
| 120F | `49 41` | `I` u8 | mode: `41` Color, `40` Mono | chế độ màu (chắc chắn tương quan) |
| 1211 | `4D 08` | `M` u8 | — | |
| 1213 | `44 00` | `D` u8 | — | |
| 1215 | `4E 04 00` | `N` u16le | — | |
| 1218 | `4E 05 00` | `N` u16le | — | |
| 121B | `50 80 00 D1` | `P` 3 byte | byte thứ 3 (121D): `00` Color, `01` Mono | |
| 121F | `54 03` | `T` u8 | — | |
| 1221 | `73 01` | `s` u8 | paper: `01` A4, `00` Letter | mã khổ giấy |
| 1223 | `53 4A 00 49 00 49 00 49 00` | `S` 4 × u16le | paper: A4 `74,73,73,73`, Letter `74,75,74,75` | chưa rõ (không suy ra được từ W/H, xem mục 13) |
| 122C | `79 00` | `y` u8 | — | |
| 122E | `55 53 04 00 02 01 00` | `U` `S` u16le=4 … | — | khối có độ dài? |
| 1235 | `51` | `Q` | — | (có thể là byte thứ 4 của khối `US`) |
| 1236 | `59 00 00` | `Y` u16le | — | toạ độ Y gốc = 0? |
| 1239 | `58 00 00` | `X` u16le | — | toạ độ X gốc = 0? |
| 123C | `49 41` | `I` u8 | mode: `41`/`40`, giống 120F | |

Lưu ý: hai byte `44 00` ở offset 0x1213 thuộc hằng `PAGE_HDR`, KHÔNG phải cờ `D` của từng pass (mục 6.4). Bộ giải mã nào quét tìm lệnh `D` phải bắt đầu sau `PAGE_HDR`.

Bốn biến thể đầy đủ (byte từ offset 120C tới 123D) mà encoder phải phát nguyên văn:

```
A4 Color:     52 02 01 49 41 4D 08 44 00 4E 04 00 4E 05 00 50 80 00 D1 54 03 73 01 53 4A 00 49 00 49 00 49 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 41
A4 Mono:      52 02 01 49 40 4D 08 44 00 4E 04 00 4E 05 00 50 80 01 D1 54 03 73 01 53 4A 00 49 00 49 00 49 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 40
Letter Color: 52 02 01 49 41 4D 08 44 00 4E 04 00 4E 05 00 50 80 00 D1 54 03 73 00 53 4A 00 4B 00 4A 00 4B 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 41
Letter Mono:  52 02 01 49 40 4D 08 44 00 4E 04 00 4E 05 00 50 80 01 D1 54 03 73 00 53 4A 00 4B 00 4A 00 4B 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 40
```

Bằng chứng tính hằng: so header của toàn bộ 82 file (48 golden và 34 probe), nhóm theo (khổ, chế độ). Mỗi nhóm chỉ có đúng một giá trị header, bất kể nội dung trang. Header không chứa chiều rộng hay chiều cao ảnh. Máy in nhận chiều rộng qua độ dài hàng sau khi giải nén (mục 7) và chiều cao qua các lệnh `F` (mục 5, 11).

## 4. Header trang: các trường phụ thuộc khổ giấy và chế độ màu

`cmp -l white-A4-Color.prn white-Letter-Color.prn` (cmp đếm offset từ 1, in giá trị bát phân) cho đúng 4 byte khác nhau trong header:

| Offset (hex) | A4 | Letter | Trường |
|---|---|---|---|
| 1222 | `01` | `00` | `s`: mã khổ giấy |
| 1226 | `49` (73) | `4B` (75) | `S`[1] |
| 1228 | `49` (73) | `4A` (74) | `S`[2] |
| 122A | `49` (73) | `4B` (75) | `S`[3] |

`S`[0] = 74 ở cả hai khổ. Phần còn lại của hai file chỉ khác ở số lệnh `F` (trang Letter ngắn hơn).

`cmp -l white-A4-Color.prn white-A4-Mono.prn` cho đúng 3 byte khác nhau trong header:

| Offset (hex) | Color | Mono | Trường |
|---|---|---|---|
| 1210 | `41` | `40` | `I` (đầu header) |
| 121D | `00` | `01` | byte thứ 3 của `P` |
| 123D | `41` | `40` | `I` (cuối header) |

Các thông số in (600 dpi, PlainNormal, Diffusion, Vivid) giữ nguyên trong mọi lần chạy nên không xác định được byte nào của header mã hoá chúng. v1 chỉ dùng đúng các thông số này, nên phát nguyên văn bốn biến thể ở mục 3 là đủ.

Thứ thật sự đổi theo khổ giấy nằm ở phần thân, không ở header:

- độ dài hàng sau khi giải nén = `W/2` byte (A4 2404, Letter 2476; mục 7);
- số lượt và lệnh kéo giấy, tính từ `H` (mục 9.3, 9.4, 11).

## 5. Lệnh bỏ qua dòng trắng

Không có lệnh "bỏ qua N dòng trắng" riêng. Vùng trắng được xử lý bằng hai cách:

1. Giữa các pass: lệnh kéo giấy `F` (`46`) + `u16le`. Giá trị tính theo đơn vị **1/40 dòng 600 dpi** (tức 1/24000 inch), nằm trong khoảng 1…0x7FFF. Mỗi lệnh `F` cộng dồn vào vị trí giấy `pos`. Muốn kéo một đoạn dài hơn 0x7FFF thì tách tham lam: phát `F FF 7F` (32767) cho tới khi phần còn lại ≤ 32767, rồi phát phần còn lại. Phần còn lại không bao giờ bằng 0.
2. Trong một pass: hàng in trống được gửi bằng một byte `Z` (mục 6).

Bằng chứng cho đơn vị:

- `white-A4-Mono.prn` offset 123E: 8 × `F FF 7F` + `F 78 72` (0x7278). Tổng 8×32767 + 29304 = 291440 = 40 × 7286 = 40 × (6868 + 418).
- `white-Letter-Mono.prn` offset 123E: 8 × `F FF 7F` + `F 78 31` (0x3178). Tổng 274800 = 40 × 6870 = 40 × (6452 + 418). Hiệu giữa A4 và Letter là 16640 = 40 × 416 = 40 × (6868 − 6452), đúng 40 đơn vị mỗi dòng.
- Vị trí hàng in khớp với ảnh: `dot-A4-Mono.prn` offset 123E `F 90 60` = 24720 = 40 × 618, và hàng in đầu tiên của pass này là y = 618 − 418 = 200, đúng dòng của điểm đen. `hline-A4-Mono.prn` offset 123E `F 30 70` = 28720 = 40 × 718, ứng với y = 300.

Trong mọi file quan sát được, giá trị `F` luôn là bội của 40, nghĩa là filter chỉ kéo giấy theo dòng nguyên. Ở chế độ Color, filter chỉ dùng các giá trị 480, 15680, 320 (12, 392, 8 dòng; mục 9.3). Ở chế độ Mono, khoảng cách bất kỳ được tách bằng `FF 7F` như trên (ví dụ `rect-A4-Mono.prn` offset 123E: `F FF 7F`, `F D1 7C` = 32767 + 31953 = 40 × 1618).

## 6. Lệnh dữ liệu raster: mã lệnh, độ dài, chọn plane

Dữ liệu raster chỉ nằm trong các pass. Mỗi pass ứng với một lượt quét ngang của đầu phun, khi giấy đang đứng ở vị trí `pos` (tổng các `F` từ đầu trang). Đặt `f = pos / 40` (tính bằng dòng).

### 6.1 Thứ tự lệnh trong một pass

- Mono: `i 76 54 32 01`, 5 × `g`, rồi đúng 209 `ENTRY`.
- Color: `D u8`, `i 76 54 32 01`, 20 × `g`, rồi đúng 840 `ENTRY` (210 hàng × 4 plane).

`i` + 4 byte `76 54 32 01` là hằng trong mọi pass của mọi file. Ví dụ: `dot-A4-Mono.prn` offset 1241, `hline-A4-Color.prn` offset 1246.

### 6.2 ENTRY: `Z` và `G`

- `Z` (`5A`), 1 byte: hàng in này của plane này không có giọt mực nào.
- `G` (`47`) + `u16le len` + `len` byte payload. Payload giải nén (mục 8) ra đúng `W/2` byte. Filter không bao giờ phát `G` cho một hàng toàn số 0: trong 167 710 lệnh `G` của bộ golden, không lệnh nào giải nén ra toàn 0. Encoder phải phát `Z` cho hàng toàn 0.
- `len` lớn nhất là 2748 (A4, hàng không có byte 0 nào: 2404 + ⌈2404/7⌉ = 2748; ví dụ `black-A4-Color.prn` offset 12FA `G BC 0A`). Hàng có nhiều byte 0 xen kẽ có thể dài hơn hàng không nén (ví dụ `grayramp-A4-Mono.prn` offset 1269 `G 13 0A` = 2579 > 2404). Vì thế encoder không được giả định payload ngắn hơn `W/2`.

### 6.3 Chọn plane và hàng

Plane và hàng in của một `ENTRY` được xác định hoàn toàn bằng chỉ số `k` (đếm từ 0) của nó trong pass:

- Mono: `r = k` (0…208), plane K. Hàng in ở `y = f − 418 + 2r`.
- Color: `r = k div 4` (0…209), plane `q = k mod 4` theo thứ tự **C, M, Y, K** (q = 0, 1, 2, 3). Hàng in ở `y = f − 420 + 2r`.

Bằng chứng: phần 6.6 và mục 9, 10.

### 6.4 `D` (chỉ ở Color)

`D` + 1 byte, đứng đầu mỗi pass Color. Giá trị quan sát được chỉ có `00` và `FF`.

- `FF` chỉ xuất hiện ở pass "slot A" (mục 9.3) có **cả** dữ liệu K **lẫn** dữ liệu C/M/Y. Ví dụ: `grayramp-A4-Color.prn` offset 1244 `D FF`.
- Mọi pass slot B/C, mọi pass chỉ có K, mọi pass chỉ có màu: luôn `00` (thống kê trên 901 pass Color, golden và probe).
- Pass slot A có cả K và màu nhưng lượng chồng mực nhỏ cũng mang `00`: `probe:mix`, `kcov`, `kmag`, `kyel`, `gray`, `wgray`, `rampband` (dải xám rộng 40 px).

Quy tắc chính xác để chọn `FF` chưa tìm ra. Nó có vẻ phụ thuộc lượng điểm K trùng điểm màu, và có thể cả lịch sử các pass trước (xem mục 13). **Khuyến nghị cho v1: luôn phát `D 00`.** Đây là giá trị filter dùng cho đa số pass, kể cả pass có K và màu nằm cạnh nhau.

### 6.5 `g`: bộ đếm mực

`g` + `u8 id` + `u8 level` + `u32le count`, 7 byte.

Mono: 5 lệnh, `id = 0`, `level = 0…4` theo thứ tự đó. `count[level]` là số pixel có mức `level` trong cả 209 hàng × `W` pixel của pass. Hàng `Z`, kể cả hàng nằm ngoài đáy trang, tính là `W` pixel mức 0. Tổng 5 count luôn bằng 209 × W (A4: 1004872).

- Bằng chứng: `dot-A4-Mono.prn` offset 1246: `g 00 00 47 55 0F 00` (1004871), `g 00 03 01 00 00 00` (1). Các count khác bằng 0. Đúng một điểm mức 3.
- `hline-A4-Mono.prn`: count = 1001359 / 225 / 0 / 2312 / 976, khớp histogram nibble của hàng giải nén.
- Kiểm trên toàn bộ 286 pass Mono (golden và probe): `count` luôn bằng histogram, không sai pass nào.

Color: 20 lệnh, 4 nhóm theo thứ tự `id = 2, 3, 1, 0`, mỗi nhóm `level = 0…4`. Filter **không** đếm dữ liệu thật ở chế độ Color:

- `count` của `level 1…4` luôn bằng 0.
- `count` của `level 0` giống nhau ở cả 4 nhóm và bằng `W × (209 − last_own)`. Ở đây `last_own` là hàng in lớn nhất (theo toạ độ `r` của pass) mà slot này phụ trách và còn nằm trong trang (`y ≤ H−2`). Tập hàng mỗi slot phụ trách nằm ở mục 9.3.

| Slot | Tập hàng phụ trách | `last_own` thường gặp | `count[0]` thường gặp (A4) |
|---|---|---|---|
| A | r = 6…209 | 209 | 0 |
| B | r ∈ {3, 6, …, 204} | 204 | 5 × 4808 = 24040 |
| C | r ∈ {0, 3, …, 201} | 201 | 8 × 4808 = 38464 |

Bằng chứng:

- `cyan-A4-Color.prn`: offset 2D082 (slot B) `g 02 00 E8 5D 00 00` = 24040. Offset 58CC4 (slot C) `g 02 00 40 96 00 00` = 38464.
- Bộ ba cuối trang A4 (A ở f = 6932): `last_own` = 177 / 171 / 168. `count[0]` = 32·W = 153856, 38·W = 182704, 41·W = 197128 (`cyan-A4-Color.prn`, 3 pass cuối; `black-A4-Color.prn` offset 893188 `D 00`, rồi `g 02 00 00 59 02 00` = 153856).
- Letter (A ở f = 6524): 36·W = 178272, 41·W = 203032, 44·W = 217888 (`cyan-Letter-Color.prn`).
- Bộ sinh lại tính `count` theo đúng công thức này và khớp từng byte với cả 82 file.

Ở Mono, `id = 0` là K. Nhóm `id` nào ứng với C, M, Y thì chưa biết (mục 13). Điều này không ảnh hưởng tới encoder, vì ở Color mọi nhóm có cùng giá trị.

### 6.6 Ví dụ đọc một pass

`hline-A4-Color.prn`. Pass đứng ở f = (480 + 15680) / 40 = 404. Có 635 `Z`, rồi `G` ở entry k = 635, tức r = 158, q = 3 (K), y = 404 − 420 + 316 = 300. Đây đúng là dòng đen của mẫu `hline` (`HLINE_Y = 300` trong `tools/mkpage/src/lib.rs`).

`dot-A4-Color.prn`: `G` ở entry k = 435, tức r = 108, q = 3 (K), y = 404 − 420 + 216 = 200. Đúng `DOT = (100, 200)`.

## 7. Định dạng dữ liệu một dòng: số bit/pixel, cỡ giọt, thứ tự bit

Sau khi giải nén, một hàng in của một plane gồm `W/2` byte (A4 2404, Letter 2476; đúng với mọi `G` trong golden: 86 454 hàng A4 dài 2404 và 81 256 hàng Letter dài 2476).

- **4 bit mỗi pixel.** Byte thứ `i` chứa pixel `2i` ở nibble cao (bit 7–4) và pixel `2i+1` ở nibble thấp (bit 3–0).
- Giá trị nibble là **mức giọt 0…4**. 0 là không phun. Các giá trị 5…15 không bao giờ xuất hiện trong mọi file quan sát được. Encoder chỉ được phát 0…4.
- Thứ tự mức theo lượng mực: 1 < 2 < 3 < 4. Bằng chứng: `grayramp-A4-Mono.prn`, phân bố mức theo cột. Vùng xám nhạt (giá trị ≈ 247) chỉ có mức 1 (6.6%). Vùng ≈ 183: mức 1 46%, mức 2 19%. Vùng ≈ 103: mức 3 55%. Vùng gần đen (≈ 7): mức 4 67%. Trang đen kín (`black-A4-Color.prn`, plane K) chủ yếu là mức 4 (12 785 046 điểm) và mức 3 (3 455 589 điểm). Một điểm đen đơn lẻ (`dot-*`) cho mức 3. Cỡ giọt vật lý của từng mức chưa đo được (mục 13).
- Cách hiểu "4 bit/pixel, mức 0…4" còn được xác nhận bằng bộ đếm `g`: ở Mono, `g 00 k` đếm đúng số nibble có giá trị `k` (mục 6.5).
- **Độ phân giải dọc là 300 dpi.** Mỗi hàng in cách nhau 2 dòng 600 dpi và nằm ở `y` chẵn. Trang A4 có 3434 = 6868/2 hàng in mỗi plane, Letter có 3226 (mục 9). Độ phân giải ngang là 600 dpi: W pixel mỗi hàng, mục 10.

Filter tự giảm ảnh 600×600 dpi xuống 600×300 bằng một bộ lọc dọc, không chỉ đơn giản lấy dòng chẵn:

- `probe:dots` có điểm đen (4807, 3001). Điểm này sinh ra hai điểm: hàng y = 3000 mức 1 và y = 3002 mức 2.
- Điểm (101, 1001) biến mất hẳn.
- Hình chữ nhật y ∈ [1200, 1800) sinh ra 301 hàng y = 1200…1800, trong đó hàng 1800 chỉ đậm khoảng một nửa (`rect-A4-Mono.prn`).

Đây là chuyện xử lý ảnh, không thuộc giao thức. Với encoder, mỗi hàng in là một hàng 300 dpi do pipeline ảnh cung cấp.

## 8. Nén

Không cần dùng Ghidra: thuật toán được suy ra trọn vẹn từ dữ liệu, rồi kiểm bằng cách nén lại.

Payload của `G` là một chuỗi các khối. Mỗi khối bắt đầu bằng một byte điều khiển `c`:

- `n = c >> 5` (0…7): số byte literal theo sau;
- `z = c & 0x1F` (0…31): số byte `00` cần chèn **trước** các byte literal.

Giải nén:

```
out = []
while còn byte:
    c = đọc 1 byte
    thêm (c & 0x1F) byte 00 vào out
    thêm (c >> 5) byte tiếp theo, nguyên văn, vào out
```

Nén, đúng thuật toán của filter. Nó tái tạo từng byte của cả 167 710 payload `G` trong 48 file golden (và mọi `G` trong probe):

```
i = 0
while i < len(row):
    z = 0
    while i < len(row) and row[i] == 0: z += 1; i += 1
    while z >= 31: phát 0x1F; z -= 31            ; 31 byte 0, 0 literal
    lit = tối đa 7 byte khác 0 liên tiếp từ row[i..]  (dừng ở byte 0 đầu tiên)
    i += len(lit)
    if len(lit) > 0 or z > 0:
        phát (len(lit) << 5) | z, rồi lit
```

Hai chi tiết phải làm đúng để khớp từng byte:

- Ngưỡng là `z >= 31`. Với 31 byte 0 rồi một literal, filter phát `1F 20 xx`, không phát `3F xx`. Bằng chứng: `grayramp-A4-Mono.prn`, có những payload chứa `1F 20 10`.
- Ở cuối hàng, nếu số byte 0 còn lại là bội của 31 thì không phát thêm byte `00` nào. Các byte 0 ở cuối hàng vẫn được mã hoá, không bị cắt bỏ.
- Byte literal là cả byte (2 pixel). Một byte như `0x30` (pixel chẵn mức 3, pixel lẻ mức 0) là literal vì khác 0.

Ví dụ: `dot-A4-Mono.prn` offset 1269: `G 4F 00`, payload 79 byte `1F 33 30 1F×75 1C`.

- `1F`: 31 byte 0.
- `33` (n = 1, z = 19): 19 byte 0, rồi literal `30`.
- 75 × `1F`, rồi `1C`: 75×31 + 28 = 2353 byte 0.

Tổng 31 + 19 + 1 + 2353 = 2404 byte. Byte 50 = `30`: pixel x = 100 có mức 3.

## 9. Thứ tự plane màu và chế độ mono

### 9.1 Mô hình đầu phun (suy ra từ dữ liệu)

- K: 210 vòi, chỉ số r = 0…209, cách nhau 1/300 inch (2 dòng).
- C, M, Y: mỗi màu chỉ phun ở các vòi có r chia hết cho 3 (r = 0, 3, …, 207). Tức là 70 vòi, cách nhau 1/100 inch.

Bằng chứng: trên toàn bộ golden Color, dữ liệu C/M/Y trong một pass chỉ có ở r ≡ 0 (mod 3) (ví dụ `cyan-A4-Color.prn`, pass đầu: r = 9, 12, …, 207). Dữ liệu K có ở mọi r từ 6 đến 209.

- Mono dùng 209 vòi K (entry r ứng với vòi r+1, vì `y = f − 418 + 2r = f − 420 + 2(r+1)`).
- Color dùng 210 hàng mỗi plane.

### 9.2 Thứ tự plane

- Color: trong một pass, các `ENTRY` xếp theo hàng, mỗi hàng 4 entry theo thứ tự **C, M, Y, K**. Bằng chứng: histogram mức theo plane, tính theo chỉ số `k mod 4`.
  - `cyan-A4-Color`: chỉ plane 0 có dữ liệu.
  - `magenta-A4-Color`: chỉ plane 1.
  - `yellow-A4-Color`: chỉ plane 2.
  - `black-A4-Color`: chỉ plane 3.
  - `red`: M và Y là chính, thêm một ít C mức 1.
  - `green`: C và Y, thêm một ít M.
  - `blue`: C và M, thêm một ít Y. Các plane này chồng lên nhau trên cùng hàng, cùng cột.
- Nhóm `g` dùng thứ tự `id` 2, 3, 1, 0 (mục 6.5). Đây là thứ tự khác với thứ tự entry.
- Mono: chỉ có plane K. Không có C/M/Y, không có composite black. Pass Mono chỉ có 209 entry, không có `D`, và `g` chỉ có `id = 0`.
- Ở Color, màu xám (`grayramp-A4-Color`, `probe:gray`, `probe:fgray`) được in bằng CMY + K (composite).

### 9.3 Lịch pass ở chế độ Color (cố định, không phụ thuộc nội dung)

Chế độ Color luôn đi theo một lịch kéo giấy cố định gồm các **bộ ba slot** A/B/C. Pass chỉ được phát ở slot có dữ liệu.

```
last = H - 2                                   ; hàng in cuối của trang
T    = ceil((last - 402) / 408) + 1            ; số bộ ba (A4: 17, Letter: 16)
phát F(12 dòng)                                ; 'F' E0 01
for t in 0 .. T-1:
    fA = 404 + 408*t
    for (slot, off, kéo_trước) in [(A,0,392), (B,8,8), (C,16,8)]:
        phát F(kéo_trước dòng)                  ; 392 → 'F' 40 3D ; 8 → 'F' 40 01
        f = fA + off ;  y(r) = f - 420 + 2r
        ô (r, plane) hợp lệ nếu 0 <= y(r) <= last và:
            K  : slot A, r = 6..209
            CMY: slot A r ∈ {6,9,…,207}; slot B r ∈ {3,6,…,204}; slot C r ∈ {0,3,…,201}
        nếu mọi ô hợp lệ đều trống: không phát gì cho slot này
        ngược lại: phát pass: D, i, 20×g (mục 6.5), rồi 840 ENTRY;
                   ô không hợp lệ hoặc trống → 'Z'
```

Hệ quả, đã kiểm trên dữ liệu:

- Mỗi bộ ba phụ trách 204 hàng in liên tiếp: y ∈ [408t − 4, 408t + 402]. Trong toạ độ của slot A, đó là r = 6…209.
- K được in một lần ở slot A. Hàng có r ≡ 0, 1, 2 (mod 3), theo toạ độ A, lấy C/M/Y lần lượt từ slot A, B (lệch +8 dòng = 4 hàng), C (lệch +16 dòng = 8 hàng).
- Mỗi hàng in y chẵn trong trang được phủ đúng một lần cho mỗi plane. Kiểm trên `blue-A4-Color`, `grayramp-A4-Color` và `cyan-Letter-Color`: mỗi plane có 3434 (A4) hoặc 3226 (Letter) hàng, không trùng, y từ 0 tới H−2.
- Các hàng r = 0…5 của slot A luôn là `Z`: chúng thuộc bộ ba trước. Ở bộ ba đầu, các hàng có y < 0 (r < 8 ở slot A) cũng là `Z`.
- Trang chỉ có K vẫn đi đủ lịch: slot B/C có lệnh `F` nhưng không có pass. Ví dụ `black-A4-Color.prn`: 17 pass, mỗi pass một slot A. Trang trắng (`white-A4-Color.prn`) chỉ gồm `F E0 01`, `F 40 3D`, (`F 40 01`, `F 40 01`, `F 40 3D`) × 16, `F 40 01`, `F 40 01`, rồi `0C`.

Bằng chứng tổng hợp:

- Lịch trên, cùng mục 6.5 và mục 8, sinh lại từng byte của cả 24 file golden Color và 17 file probe Color. Lệnh `D` được lấy từ file gốc.
- Ví dụ `rect-A4-Color.prn`: pass ở f = 1220, 1628, 2036 (slot A của t = 2, 3, 4).
- Các trang có màu đặc (`cyan`, `blue`, …): pass ở f = 404, 412, 420, 812, …

### 9.4 Lịch pass ở chế độ Mono (phụ thuộc nội dung)

```
pos = 0 ; next_free = 0 ; last_y0 = không có
for y in các hàng in (y chẵn) có ít nhất một pixel K khác 0, tăng dần:
    if y < next_free: continue                  ; đã nằm trong pass trước
    y0 = y ; f = y0 + 418
    phát F(f - pos) (tách theo mục 5) ; pos = f
    phát pass: i, 5×g (histogram 209 hàng, mục 6.5),
               209 ENTRY cho hàng y0, y0+2, …, y0+416 (hàng trống hoặc y > H-2 → 'Z')
    next_free = y0 + 418 ; last_y0 = y0
if last_y0 không có hoặc last_y0 + 418 < H:
    phát F(H + 418 - pos)                       ; mục 11
```

Bằng chứng:

- Mỗi pass bắt đầu đúng ở hàng có mực đầu tiên chưa được phủ. `rect-A4-Mono.prn`: pass ở f = 1618 (y0 = 1200) và f = 2036 (y0 = 1618).
- `probe:gaps-A4-Mono.prn` có các vạch ở y = 100, 1500, 1700, 5000. Kết quả là pass ở y0 = 100, 1500 và 5000. Vạch 1700 nằm trong pass y0 = 1500.
- `black-A4-Mono.prn`: 17 pass cách đều 418 dòng (`F 50 41` = 16720).
- Bộ sinh lại khớp từng byte với cả 24 file golden Mono và 17 file probe Mono.

## 10. Toạ độ ngang: ánh xạ cột pixel → byte

- Pixel cột `x` (0 ≤ x < W) nằm ở byte `x >> 1` của hàng đã giải nén. Nếu `x` chẵn thì ở nibble cao, nếu `x` lẻ thì ở nibble thấp.
- Không có lề trái hay offset nào được thêm vào: cột 0 của ảnh vào là nibble cao của byte 0, cột W−1 là nibble thấp của byte W/2−1. Ảnh vào của filter đã có kích thước bằng vùng in được, nên lề vật lý do máy in tự xử lý.

Bằng chứng:

- `dot-A4-Mono.prn` offset 126C: byte 50 = `30`, tức x = 100 (chẵn, nibble cao).
- `probe:dots-A4-Mono.prn`:
  - (2000, 0) → byte 1000 = `10` (nibble cao);
  - (103, 2002) → byte 51 = `03` (nibble thấp);
  - (0, 4000) → byte 0 = `30`;
  - (4807, 3001) → byte 2403, nibble thấp;
  - (2001, 6867) → byte 1000 = `02` (nibble thấp).
- `rect-A4-Mono.prn`: mọi điểm của hình chữ nhật nằm ở x = 600…1199, đúng `RECT`.

Toạ độ dọc: mục 6.3. Hàng in của entry r có `y = f − 420 + 2r` (Color) hoặc `y = f − 418 + 2r` (Mono), với f là tổng `F`/40 từ đầu trang.

## 11. Kết thúc trang và kết thúc job

- Sau pass hoặc lệnh `F` cuối cùng của trang: một byte `0C` (form feed).
- Trang tiếp theo bắt đầu ngay bằng `1B 7C 01 00 0E` + `PAGE_HDR` (mục 3).
- Hết job: `1B 40`. Đây là 2 byte cuối của mọi file, ví dụ `white-A4-Color.prn` offset 12DB.

Lệnh `F` cuối trang:

- **Color:** lịch ở mục 9.3 kết thúc bằng `F(8)` của slot C thuộc bộ ba cuối, cộng pass C nếu có. Không có `F(392)` sau đó. Tổng kéo giấy là `404 + 408(T−1) + 16` dòng: A4 6948, Letter 6540.
- **Mono:** nếu trang không có pass nào, hoặc pass cuối chưa phủ tới đáy trang (`last_y0 + 418 < H`), thì kéo giấy thêm để tổng bằng `H + 418` dòng. Ngược lại thì không có `F` cuối.
  - `rect-A4-Mono.prn`, từ offset 1F9C2: 6 × `F FF 7F` + `F 56 34`. Tổng 210000 = 40 × (7286 − 2036).
  - `dot-A4-Mono.prn` offset 138B: 8 × `F FF 7F` + `F E8 11`, tổng tới 7286.
  - `black-A4-Mono.prn`: pass cuối có y0 = 6688, phủ tới 7104 ≥ H. File kết thúc bằng `… 5A 0C 1B 40`, không có `F`.
  - `probe:dots-A4-Mono.prn`: pass cuối y0 = 6866, cũng không có `F`.

## 12. Các trường thay đổi theo lần chạy

**Không có.**

- Task 2 chạy filter hai lần trên cùng đầu vào và được kết quả giống hệt từng byte (DETERMINISTIC).
- `probe:multi-A4-*.prn` (hai trang trong một job) bằng đúng phép ghép từng byte của hai file chạy riêng (mục 1). Tức là không có số thứ tự job, số trang hay dấu thời gian nào.
- Mọi file `.log` (stderr của filter) đều rỗng.
- Byte duy nhất phụ thuộc nội dung mà mục này chưa mô tả bằng công thức là cờ `D` (mục 6.4). Nó vẫn tất định theo nội dung.

## 13. Câu hỏi còn mở

Các câu hỏi dưới đây không chặn v1 (A4/Letter, giấy thường, 600 dpi, màu và mono), vì v1 phát nguyên văn những gì đã quan sát được.

1. **Quy tắc chọn `D FF`** (mục 6.4).
   - v1 phát `D 00`. Giá trị này hợp lệ: filter dùng nó cho 836 trên 901 pass Color đã quan sát, kể cả pass có K và màu cùng hàng.
   - Theo quan sát, `FF` chỉ xuất hiện khi K và màu chồng lên nhau nhiều trong cùng một pass slot A, và có vẻ phụ thuộc cả pass trước. Ví dụ trong `probe:dthr2`, dải xám 56 px ở bộ ba t = 5 cho `FF`, còn dải 60 px ở bộ ba t = 1 (không có dải nào trước nó) cho `00`.
   - Ý nghĩa của `D FF` có lẽ là giảm tốc hoặc chờ khô để chống lem. Ảnh hưởng (nếu có) chỉ là chất lượng hoặc tốc độ ở vùng tối có cả K và màu. Chưa kiểm trên máy thật. Muốn tìm đúng quy tắc thì cần đọc mã (Ghidra) ở giai đoạn 2.
2. Ý nghĩa từng trường hằng trong `PAGE_HDR` (`R`, `M`, `D`, `N`, `P`, `T`, `S`, `y`, `US…`, `Q`, `Y`, `X`), ý nghĩa của `ESC | 01 00 0E` và của hằng `i 76 54 32 01`. Cần biết khi hỗ trợ giấy hoặc độ phân giải khác.
3. `id` của `g` ứng với C, M, Y (đã biết `0` = K). Ở Color, mọi nhóm có cùng giá trị nên encoder không cần biết.
4. Cỡ giọt vật lý của mức 1…4. Cần cho pipeline màu giai đoạn 2. v1 chỉ cần thứ tự 1 < 2 < 3 < 4.
5. Bộ lọc dọc 600 → 300 dpi mà filter dùng (mục 7). Đây là chuyện xử lý ảnh của giai đoạn 2.
6. Trường hợp biên ở Mono khi `last_y0 + 418 == H` đúng bằng nhau. Chưa gặp trong dữ liệu. Công thức ở mục 9.4 coi trường hợp này là đã phủ đáy trang nên không phát `F` cuối. Nếu sai thì chỉ thiếu một đoạn kéo giấy trước `0C`, mà `0C` vẫn đẩy trang ra.
7. Máy in có thật sự dùng bộ đếm `g` không (để ước lượng mực?). Filter ghi count = 0 cho dữ liệu thật ở chế độ Color, nên nhiều khả năng máy in không bắt buộc giá trị đúng. v1 vẫn tái tạo đúng công thức.

## Phụ lục A. Ảnh thử bổ sung (probe)

Mọi ảnh là PPM P6 600 dpi, nền trắng, A4 4808×6868, tạo bằng các script `golden/probe/mkprobe*.py`. Mỗi ảnh được chạy qua `t700w-golden` ở cả Color và Mono. Hình chữ nhật ghi theo dạng `(x0, y0, x1, y1)`, x1 và y1 không thuộc hình.

| Tên | Nội dung | Dùng cho |
|---|---|---|
| `dots` | điểm đen đơn tại (101,1001), (103,2002), (4807,3001), (0,4000), (2000,0), (2001,6867), (1000,5001), (1002,5002) | mục 7, 10 |
| `gaps` | vạch đen x 100…3999 tại y 100–109, 1500–1509, 1700–1709, 5000–5003 | mục 9.4 |
| `mix` | cyan (0,500,1000,520); đen (0,1000,1000,1020); cyan (0,2000,1000,2020) + đen (2000,2000,3000,2020); đỏ (0,3000,1000,3010) | mục 6.4, 9.3 |
| `multi` | 2 trang trong một luồng: trang trắng, rồi trang có điểm (100,200) | mục 1, 3, 12 |
| `dkcyan`, `gray`, `kcov`, `kcrow`, `kmag`, `kyel` | các mảng 1000×40 px: cyan tối, xám 128, K + C chồng nhau, K/C khác hàng, K cạnh M, K cạnh Y | mục 6.4 |
| `fgray`, `wgray`, `rampband`, `ramphalf`, `kcfull` | xám 128 cả trang; dải xám rộng toàn trang cao 40 px; dải gray ramp (toàn chiều rộng / nửa chiều rộng) cao 40 px; dải K rồi dải C khác hàng | mục 6.4 |
| `dthr`, `dthr2` | các dải xám toàn chiều rộng, cao 50…400 px, mỗi dải ở một bộ ba khác nhau, với độ xám 64/128/200/250 | mục 6.4 |

## Phụ lục B. Kiểm chứng

Các script nằm trong `golden/probe/` (xem `golden/probe/README.md`). Chúng là công cụ phân tích, không phải mã sản phẩm.

- `verify_all.py` tách mỗi file theo ngữ pháp mục 1. Nó báo lỗi ở byte đầu tiên không khớp ngữ pháp, ở hàng giải nén sai độ dài và ở hàng nào được in hai lần. Sau đó nó dựng lại file từ ảnh plane đã giải mã, theo mục 3, 5, 6.5, 8, 9.3, 9.4, 11, rồi so từng byte.
  - Kết quả: 82/82 file (48 golden, 34 probe) tách được hết, không còn byte thừa.
  - Cả 82 file được dựng lại giống hệt từng byte. Đầu vào duy nhất lấy từ file gốc là danh sách giá trị `D`.
- `walk.py` liệt kê từng lệnh kèm offset cho `white-A4-Color.prn` (59 lệnh), `hline-A4-Color.prn` (84 lệnh) và `grayramp-A4-Mono.prn` (3561 lệnh). Các lệnh liền nhau phủ kín từ byte 0 tới byte cuối.
- `check_patterns.py` giải mã ảnh plane của cả 48 file golden và so với hình học của mẫu trong `tools/mkpage/src/lib.rs`: plane nào có mực, khung bao, số hàng. Kết quả: 48/48 khớp.
  - `dot`: một điểm K tại (100, 200).
  - `hline`: K ở hàng y = 300, phủ hết chiều rộng.
  - `rect`: K ở x = 600…1199, y = 1200…1800.
  - Màu đặc: đúng plane, phủ 0…W−1 × 0…H−2, 3434 hoặc 3226 hàng.
