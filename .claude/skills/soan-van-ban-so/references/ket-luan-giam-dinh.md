# Biểu mẫu Kết luận giám định tư pháp (giám định tập thể) — Sở VHTTDL Cần Thơ

Rút từ 2 kết luận đã làm (bản sao cục bộ ở `<thư mục dữ liệu>\mau-giam-dinh\`, có dữ liệu cá nhân — không chia sẻ ra ngoài):
- Mẫu 1 — trưng cầu của cơ quan An ninh điều tra, 24 bài Facebook, 4 trang.
- Mẫu 2 — trưng cầu của cơ quan Cảnh sát điều tra, 79 trang tài liệu, 7 trang (dự thảo).
Căn cứ chuyên môn: Luật Giám định tư pháp 105/2025/QH15, TT 04/2026/TT-BVHTTDL (xem thêm skill `gdtp-mxh-ttdt`).

Dựng bằng `"loai": "ket_luan_giam_dinh"` — ví dụ đầy đủ: `vi-du/ket_luan_giam_dinh.json`.

## Thể thức
- A4, lề 2/2/3/2 cm, Times New Roman, số trang giữa đầu trang từ trang 2.
- Phần đầu (bảng 2 cột, không có số/ký hiệu, không có ngày ở đầu):
  - Trái: `SỞ VĂN HÓA, THỂ THAO VÀ DU LỊCH` / `THÀNH PHỐ CẦN THƠ` (13, thường) / **`GIÁM ĐỊNH TẬP THỂ`** (13, đậm).
  - Phải: **Quốc hiệu** (13, đậm) / **Tiêu ngữ** (13–14, đậm) + đường kẻ dưới.
- Tên văn bản: **KẾT LUẬN GIÁM ĐỊNH** / **CÁC NỘI DUNG THEO QUYẾT ĐỊNH TRƯNG CẦU GIÁM ĐỊNH** / **SỐ <số QĐ trưng cầu>** — in hoa, đậm, căn giữa.
- Nội dung: 14, căn đều, thụt 1 cm, giãn dòng 1,25, cách đoạn 3 pt (gạch đầu dòng 1,5 pt).
- Cuối: **CHỮ KÝ CÁC THÀNH VIÊN GIÁM ĐỊNH TẬP THỂ** / *(Ký và ghi rõ họ, tên)* / họ tên các thành viên (đậm, 2 người một hàng) → **XÁC NHẬN CỦA SỞ VĂN HÓA, THỂ THAO VÀ DU LỊCH / THÀNH PHỐ CẦN THƠ** → câu xác nhận → khối ký bên phải: *Cần Thơ, ngày … tháng … năm …* / KT. GIÁM ĐỐC / PHÓ GIÁM ĐỐC / họ tên.

## Bố cục nội dung (bắt buộc đủ 8 mục, đúng tên mục)
Mở đầu: "Căn cứ Quyết định số …/QĐ-SVHTTDL ngày … của Sở … về việc thực hiện giám định tư pháp theo Quyết định trưng cầu giám định số … ngày … của …, các thành viên giám định tập thể đã tiến hành giám định các nội dung yêu cầu và kết luận giám định như sau:"
1. **Người giám định tư pháp:** mỗi người một dòng "- Bà/Ông <họ tên>, <chức vụ, đơn vị> - Người giám định tư pháp theo vụ việc."
2. **Người trưng cầu giám định:** a) Cơ quan tiến hành tố tụng; b) Người tiến hành tố tụng (cấp bậc, họ tên, chức vụ); c) Văn bản trưng cầu giám định số … ngày ….
3. **Thông tin xác định đối tượng giám định:** số trang/bài (số kèm chữ trong ngoặc), nền tảng, tên tài khoản, UID, đường link, người sử dụng (năm sinh, CCCD, nơi cư trú), khoảng thời gian; tình trạng tài liệu ("còn nguyên vẹn, không có dấu hiệu tẩy xóa, sửa chữa").
4. **Thời gian tiếp nhận văn bản trưng cầu giám định.**
5. **Nội dung yêu cầu giám định:** chép đúng các nội dung trong QĐ trưng cầu, đặt tên ND1, ND2… (hoặc "Nội dung 1", "Nội dung 2").
6. **Phương pháp thực hiện giám định:** đọc toàn bộ, phân tích, phân nhóm; đối chiếu văn bản pháp luật; giám định tập thể thống nhất theo đa số.
7. **Kết luận về đối tượng giám định:** mỗi nội dung một tiểu mục 7.1, 7.2…; nêu phạm vi kết luận → kết luận rõ ràng in đậm gạch chân (**CÓ VI PHẠM.** / **KHÔNG …**) → "Cụ thể, x/y (bằng chữ) bài viết …" → phân nhóm "- Nhóm 1 (Bài/trang …): …" kèm trích dẫn nguyên văn ngắn trong ngoặc kép → phần còn lại không vi phạm. Tiểu mục cuối **7.3. Điều khoản pháp luật xác định (vi phạm):** điểm, khoản, điều, tên văn bản, số, ngày, cơ quan ban hành, nội dung trích.
8. **Thời gian, địa điểm hoàn thành việc giám định:** ngày hoàn thành; địa điểm (trụ sở cơ quan — lấy từ `dia_chi` trong cấu hình); "Kết luận giám định này gồm … trang, được làm thành 04 (bốn) bản …: - Cơ quan trưng cầu giám định: 02 (hai) bản; - Lưu hồ sơ giám định: 02 (hai) bản."; câu chốt "Bản kết luận giám định này đã được tập thể các thành viên giám định thảo luận, thông qua, đồng ký tên và chịu trách nhiệm như nhau trước pháp luật./."

## Văn phong
- Khách quan, chỉ kết luận trong phạm vi chuyên môn và tài liệu được cung cấp; không kết luận tội danh, không thay thẩm quyền xử lý của cơ quan tố tụng.
- Số lượng ghi số kèm chữ: "176 (một trăm bảy mươi sáu) trang", "12/24 (mười hai trên hai mươi bốn) bài viết".
- Trích dẫn nội dung bài đăng nguyên văn trong ngoặc kép, giữ nguyên lỗi chính tả.
- Ngày tháng trong kết luận giám định LUÔN ghi dài "ngày 03 tháng 7 năm 2026" (người dùng đã chốt 21/12/2026) — ngoại lệ của quy ước dd/mm/yyyy dùng cho văn bản hành chính thường.

## Lỗi phát hiện trong bản gốc (tránh lặp lại)
- Mẫu 1: số QĐ trưng cầu ở tên văn bản bị đảo chữ số so với mục 2c và đoạn căn cứ; lề dưới 1,25 cm (NĐ 30 yêu cầu 2–2,5 cm).
- Mẫu 2: danh sách điều khoản 7.3 đánh số 1), 2), 3), 5), 6) — thiếu 4).
- `soanthao kiem-tra` tự kiểm tra: đủ 8 mục, số QĐ trưng cầu ở tên văn bản khớp mục 2c, đánh số liệt kê liên tục.
