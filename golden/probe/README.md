# Công cụ phân tích giao thức (probe)

Các script Python này là công cụ phân tích dùng để suy ra và kiểm chứng `docs/protocol.md`. Chúng không phải mã sản phẩm và không được driver gọi tới. Chỉ cần Python 3 (không cần thư viện ngoài); chạy từ thư mục gốc repo, ví dụ `python3 golden/probe/verify_all.py golden/out/*.prn`.

## Từng script

- `verify_all.py`: tách (parse) từng file `.prn` theo ngữ pháp trong protocol.md rồi dựng lại từng byte (regen) và so sánh.
- `check_patterns.py`: giải mã ảnh plane của các file trong `golden/out/` và so với hình học của mẫu thử (khung bao, số hàng, plane có mực).
- `walk.py`: liệt kê từng lệnh kèm offset của một file `.prn`, ghi vào `golden/probe/out-walk/`.
- `tok.py`: bộ tách token mức thấp cho luồng lệnh (dùng bởi `passes.py`).
- `passes.py`: gom token thành các pass (feed, cờ `D`, các entry `G`/`Z`).
- `dec1.py`: giải nén và nén một hàng (`decode`, `encode`).
- `checkenc.py`: kiểm tra thuật toán nén tái tạo đúng từng byte mọi payload `G` của golden.
- `hist.py`: histogram mức mực (0..4) theo từng plane của file `.prn`.
- `pix.py`: in danh sách điểm ảnh có mực (plane, x, y, mức) của một file `.prn`.
- `dstat.py`, `dstat2.py`: thống kê K, CMY và lượng mực chồng nhau theo pass, để tìm quy luật của cờ `D`.
- `mkprobe.py`, `mkprobe2.py` ... `mkprobe5.py`: sinh ảnh thử PPM bổ sung (Phụ lục A của protocol.md) vào `golden/probe/in`, `in2` ... `in5`.

## Tạo lại ảnh thử và kết quả

Ảnh thử (`in*/`) và kết quả (`out*/`) đều bị `.gitignore`, phải tạo lại khi cần. Cần image Docker `t700w-golden` (xem `golden/Dockerfile`, `golden/run.sh`).

```sh
cd golden/probe
python3 mkprobe.py            # tương tự mkprobe2.py ... mkprobe5.py
mkdir -p out
docker run --rm --platform linux/386 -v "$PWD/in:/in:ro" -v "$PWD/out:/out" t700w-golden
# lặp lại với in2/out2 ... in5/out5
```

Sau đó chạy `python3 dstat.py` hoặc `python3 dstat2.py out2/*.prn` để phân tích.
