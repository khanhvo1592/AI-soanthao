---
name: soan-van-ban-so
description: Soạn và dựng file Word (.docx) văn bản hành chính của Sở Văn hóa, Thể thao và Du lịch TP Cần Thơ đúng thể thức NĐ 30/2020/NĐ-CP và đúng mẫu trình bày Sở đang dùng (công văn, quyết định, tờ trình, kế hoạch, báo cáo, thông báo, giấy mời, hướng dẫn...). Dùng khi người dùng yêu cầu soạn/viết/dựng/xuất văn bản, công văn, tờ trình, quyết định ra file Word; khi cần rà soát thể thức một file .docx có sẵn; hoặc chuyển .doc sang .docx. Kích hoạt cả khi người dùng chỉ nói "soạn CV", "làm tờ trình", "viết công văn gửi xã phường", "kiểm tra thể thức".
---

# Soạn văn bản Word đúng thể thức — Sở VHTTDL TP Cần Thơ

Skill này dựng file `.docx` bằng lệnh `soanthao` (không gõ tay XML), theo thể thức đã rút ra từ 7 văn bản mẫu của Sở (lưu ở `<thư mục dữ liệu>\mau\`) và NĐ 30/2020/NĐ-CP.

- Quy định thể thức chi tiết (cỡ chữ, kiểu chữ, vị trí từng thành phần): `references/the-thuc-nd30.md`
- Thông lệ riêng của Sở (ký hiệu, người ký, nơi nhận, cách hành văn): `references/thong-le-so.md`
- Căn cứ pháp lý, điều khoản, mức phạt: tra nguyên văn trong kho của skill `van-ban-qppl` trước khi viện dẫn
- Ví dụ spec: `vi-du/cong_van.json`, `vi-du/quyet_dinh.json`, `vi-du/to_trinh.json`

## Quy trình

1. **Xác định loại văn bản và thông tin bắt buộc.** Nếu người dùng chưa nêu, hỏi gọn (một lần) những gì không tự suy ra được: nơi nhận (Kính gửi), người ký/quyền hạn ký, phòng soạn thảo. Phòng mặc định của người dùng là **TTBCXB** (Thông tin - Báo chí - Xuất bản); người ký mặc định `KT. GIÁM ĐỐC / PHÓ GIÁM ĐỐC`. Xem `references/thong-le-so.md`.
2. **Soạn nội dung** theo văn phong hành chính (xem phần "Hành văn" trong `references/thong-le-so.md`). Căn cứ pháp lý phải ghi đầy đủ: *loại, số ký hiệu, ngày tháng năm, cơ quan ban hành, trích yếu*. **Ngày ban hành của văn bản nêu ở các dòng "Căn cứ …;" đầu văn bản viết dài** ("ngày 24 tháng 6 năm 2026"); **mọi ngày khác trong trích yếu và nội dung viết `dd/mm/yyyy`** (vd "ngày 17/12/2026"), kể cả ngày hiệu lực và ngày của văn bản được nhắc lại bên trong dòng căn cứ. Dòng "Cần Thơ, ngày … tháng … năm …" ở đầu văn bản giữ dạng đầy đủ. Xếp căn cứ theo hiệu lực pháp lý: luật, nghị định, thông tư trước, quyết định của UBND thành phố sau. **Ngoại lệ: kết luận giám định luôn ghi ngày dài.** Không bịa số hiệu văn bản; nếu không chắc, để `[số …]` và nói rõ cho người dùng.
3. **Ghi spec JSON** (UTF-8) vào thư mục làm việc, ví dụ `<thư mục dữ liệu>\van-ban\<tên>.json`.
4. **Dựng file**:
   ```
   soanthao tao <spec.json> <ra.docx> --ho-so cau-hinh.json
   ```
   Nếu chưa có `soanthao.exe` trên PATH: `cargo build --release -p vanban-cli` rồi gọi `target\release\soanthao.exe`.
5. **Rà soát & xem trước** (bắt buộc trước khi giao):
   ```
   soanthao kiem-tra <ra.docx>
   soanthao xem-truoc <ra.docx>
   soanthao so-sanh <ban-cu.json> <ban-moi.json>
   ```
   `xem-truoc` dùng MS Word xuất PDF + PNG từng trang vào `_xem_truoc/` cạnh file; mở PNG để tự kiểm tra bằng mắt: quốc hiệu không xuống dòng, đường kẻ dưới tiêu ngữ/tên cơ quan, chữ ký không bị tách sang trang mới một mình. Sửa spec rồi dựng lại nếu cần.
6. Giao file `.docx` cho người dùng (đường dẫn đầy đủ), tóm tắt các chỗ cần họ điền/xác nhận.

## Giao diện soạn thảo (sửa trực tiếp trước khi xuất)

Người dùng thích sửa nội dung trực tiếp trước khi xuất file. Sau khi ghi spec JSON vào `<thư mục dữ liệu>\van-ban\`, nhắc họ mở giao diện:

- Nháy đúp `<thư mục dữ liệu>\Mo giao dien soan thao.bat`, hoặc chạy `cargo run -p soan-thao-van-ban`
- Giao diện kiểu MS Word: gõ và sửa **trực tiếp trên trang A4** (trích yếu, Kính gửi, nội dung, Nơi nhận, người ký…). Ribbon gồm: Tệp (Mới từ mẫu, Mở, Lưu, Xuất Word), Trang chủ (đậm/nghiêng, bộ **Kiểu đoạn** Đoạn văn/Tiêu đề lớn/Mục/Tiểu mục/Giữa đậm/Giữa nghiêng/Kết luận, di chuyển/xóa đoạn, Tìm-thay thế), Chèn (bảng, mục, ký hiệu ./., […], ngày hôm nay), Thể thức (loại, số, ký hiệu, ngày, người ký), AI, Xem (chế độ **Bản Word thật**, ngăn điều hướng, thước, thu phóng, kiểm tra thể thức); tab ngữ cảnh "Bảng" khi con trỏ ở trong bảng. Phím tắt: Ctrl+S, Ctrl+B/I, Ctrl+Z/Y, Ctrl+F/H, Ctrl+Alt+0…3 (kiểu đoạn). Bản giao diện cũ lưu ở `giao_dien/index_cu.html`.
- Nút **Xuất .docx** lưu JSON + xuất .docx cùng tên; nếu file .docx đang mở trong Word thì lưu thêm hậu tố giờ `(HHMMSS)`.
- Khi Claude cần sửa tiếp, đọc lại file JSON (người dùng có thể đã sửa qua giao diện).
- **AI trong giao diện** (gọi Claude CLI `claude -p` đã đăng nhập): "🤖 Soạn bằng AI" (từ ý chính + tài liệu gốc), tab AI sửa đoạn đang đặt con trỏ (viết lại văn phong Sở / rút gọn / trang trọng / chỉnh chính tả / yêu cầu riêng — hiện đề xuất để bấm Áp dụng), "🔎 Rà văn phong". Biến môi trường `SOAN_THAO_MODEL` (opus/sonnet) để chọn model.

## Ứng dụng cài đặt (Windows) và cấu hình cơ quan

- Đóng gói: `powershell -ExecutionPolicy Bypass -File dong-goi\build.ps1` → `dong-goi\Output\SoanThaoVanBan-Setup-<ver>.exe` (Tauri/Rust + Inno Setup, cài cho người dùng hiện tại, không cần quyền admin).
- Dữ liệu mặc định là thư mục gốc kho mã (chạy mã nguồn) hoặc `Documents\SoanThaoVanBan` (bản cài); đổi trong Tệp > Cài đặt cơ quan (ghi `%APPDATA%\SoanThaoVanBan\vi-tri.json`). Biến môi trường `SOAN_THAO_DATA` ghi đè tất cả.
- Tên cơ quan chủ quản, tên cơ quan, ký hiệu viết tắt, địa danh, người ký, phòng, nơi nhận mặc định… ở `<dữ liệu>\cau-hinh.json`; bộ sinh tự lấy làm mặc định (spec ghi rõ thì spec thắng).

## Kho văn phong (bổ sung dần)

- Văn bản mẫu: `<thư mục dữ liệu>\mau\` (.docx/.doc). Sau khi thêm, chạy `soanthao hoc-mau` (giao diện tự chạy khi tải lên) → `<thư mục dữ liệu>\kho-van-phong\chi-muc.json`.
- Quy ước của người dùng: `<thư mục dữ liệu>\kho-van-phong\quy-uoc.md` — **Claude cũng phải đọc và tuân theo file này khi soạn**, và khi người dùng sửa văn phong/đưa yêu cầu mang tính lâu dài thì ghi thêm một dòng vào đây.
- Khi soạn ngoài giao diện, Claude đọc 1–2 văn bản mẫu cùng loại trong chỉ mục để bám văn phong.

## Cấu trúc spec

```json
{
  "loai": "cong_van | quyet_dinh | to_trinh | ke_hoach | bao_cao | thong_bao | giay_moi | huong_dan | bien_ban | chuong_trinh | phuong_an | de_an | quy_che",
  "don_vi_soan": "TTBCXB",              // viết tắt phòng soạn thảo → ký hiệu CV và "Lưu: VT, TTBCXB."
  "so": "",                              // để trống: "Số:      /..." cho văn thư cấp số
  "so_ky_hieu": "",                      // ghi đè toàn bộ ký hiệu nếu cần, vd "SVHTTDL-VP"
  "trich_yeu": "…",                      // CV: tự thêm "V/v"; loại khác: dòng in đậm dưới tên loại, "\n" để ngắt dòng
  "ngay": "05/01/2026",                  // tùy chọn; bỏ trống → "Cần Thơ, ngày   tháng   năm <nam>"
  "nam": 2026,
  "thang": 12,                           // tùy chọn: ghi sẵn tháng, để trống ngày
  "kinh_gui": "Một nơi" | ["Nhiều nơi", "..."],   // không dùng cho QĐ
  "can_cu": ["Căn cứ ...", "Theo đề nghị của ..."], // QĐ: in nghiêng, tự thêm ; và . cuối
  "tham_quyen": ["GIÁM ĐỐC SỞ VĂN HÓA, THỂ THAO VÀ DU LỊCH", "THÀNH PHỐ CẦN THƠ"], // chỉ QĐ
  "noi_dung": [ "đoạn văn", "## 1. Tiêu đề mục", {"bang": [[...]]}, ... ],
  "noi_nhan": ["Như trên;", "Lưu: VT, TTBCXB."],
  "ky": {"quyen_han": "KT. GIÁM ĐỐC", "chuc_vu": "PHÓ GIÁM ĐỐC", "ho_ten": "Nguyễn Văn A", "dong_trong": 4},
  "phu_luc": [{"ten": "Danh sách …", "ngang": false, "noi_dung": ["…", {"bang": [[...]]}]}], // tùy chọn; đặt sau chữ ký
  "cau_hinh": {"co_chu": 14, "gian_dong": 1.0, "cach_doan_truoc": 6, "thut_dau_dong": 1.27}
}
```

### Cú pháp từng dòng trong `noi_dung`

| Viết | Kết quả |
|---|---|
| `văn bản thường` | đoạn căn đều, thụt đầu dòng 1,27 cm, cỡ 14 |
| `# I. TIÊU ĐỀ LỚN` / `# Chương I` | đậm (Chương/Mục/Phần tự căn giữa) |
| `## 1. Tiêu đề mục` | đậm |
| `### a) Tiêu đề nhỏ` | đậm nghiêng |
| `- gạch đầu dòng;` | giữ nguyên dấu "-", thụt như đoạn thường |
| `> (Đính kèm …)` | căn giữa, nghiêng |
| `^ DÒNG GIỮA ĐẬM` | căn giữa, đậm |
| `!! CÓ VI PHẠM.` | đậm, gạch chân (dòng kết luận) |
| `**đậm**`, `*nghiêng*`, `***đậm nghiêng***` | định dạng trong dòng |
| `Điều 1. …` (trong QĐ) | tự in đậm "Điều 1." |
| `{"bang": [[hàng tiêu đề], [..]], "do_rong": [cm,…], "tieu_de": "…", "co_chu": 13}` | bảng kẻ ô, hàng đầu đậm căn giữa; thêm `"ngang": true` để bảng rộng nằm trên trang giấy ngang riêng (cột tự giãn kín trang, đề mục ngay trước đi cùng bảng) |

Câu kết (vd `Trân trọng./.` hoặc `… để biết, thực hiện./.`) viết như một dòng cuối của `noi_dung`. Văn bản phải kết thúc bằng `./.`

### Phụ lục và viện dẫn

- Mỗi phần tử của `phu_luc` là một phụ lục: `noi_dung` theo đúng cú pháp trên, `"ngang": true` nếu cả phụ lục nằm ngang. Máy tự ghi "Phụ lục I, II…" (chỉ đánh số khi có từ hai phụ lục), dòng "(Kèm theo …)" và đánh số trang riêng; muốn ghi khác thì thêm `kem_theo`.
- Số trang mặc định đã đúng NĐ 30, không cần khai. Chỉ khi người dùng yêu cầu khác mới thêm `"cau_hinh": {"so_trang": {…}}` với những khóa cần đổi: `hien` (false: không in), `vi_tri` ("tren"/"duoi"), `can_le` ("trai"/"giua"/"phai"), `co_chu`, `bat_dau`, `trang_dau` (true: hiện cả ở trang đầu), `phu_luc_rieng` (false: số chạy tiếp sang phụ lục). `soanthao kiem-tra` cảnh báo điểm khác quy định.
- Nội dung văn bản phải có câu dẫn tới phụ lục ("… theo Phụ lục kèm theo").
- Viện dẫn lần đầu ghi đủ loại, số ký hiệu, ngày, cơ quan, trích yếu; lần sau chỉ ghi loại và số, ký hiệu. `soanthao kiem-tra` cảnh báo chỗ thiếu hoặc lặp.

## Kết luận giám định tư pháp

`"loai": "ket_luan_giam_dinh"` — bố cục riêng (không số/ký hiệu, không Kính gửi/Nơi nhận; 8 mục bắt buộc; chữ ký thành viên + xác nhận của Sở). Đọc `references/ket-luan-giam-dinh.md` trước khi soạn; khung mẫu `vi-du/ket_luan_giam_dinh.json`. Trường riêng: `so_qd_trung_cau`, `thanh_vien` (họ tên các giám định viên), `xac_nhan`, `ky` (người ký xác nhận), `ngay` (ngày xác nhận). Trong nội dung dùng `!! CÓ VI PHẠM.` cho dòng kết luận in đậm gạch chân. Kết hợp skill `gdtp-mxh-ttdt` cho phần chuyên môn.

`"loai": "ghi_nhan_giam_dinh"` — Văn bản ghi nhận quá trình thực hiện giám định tư pháp: cùng phần đầu với kết luận; tên "VĂN BẢN GHI NHẬN / QUÁ TRÌNH THỰC HIỆN GIÁM ĐỊNH TƯ PHÁP"; 4 mục (1. Tình trạng tài liệu…, 2. Thời gian, địa điểm thực hiện giám định, 3. Nội dung, diễn biến quá trình… (3.1–3.3, bảng từng bài), 4. Những vấn đề phát sinh…); ký "CÁC GIÁM ĐỊNH VIÊN" + `nguoi_giup_viec` (`{"ho_ten": …}`), không có xác nhận của Sở. Ví dụ thật để cục bộ trong `<thư mục dữ liệu>\GiamDinh\` (không công khai). Các trường tùy chỉnh chung: `ten_van_ban`, `tieu_de_phu`, `tieu_de_ky`, `xac_nhan_so` (false = bỏ xác nhận).

## Lưu ý

- Script đã tự lo: khổ A4, lề 2/2/3/2 cm, Times New Roman, bảng tiêu đề 2 cột không viền, đường kẻ dưới tên cơ quan và tiêu ngữ, số trang giữa đầu trang (ẩn ở trang 1), khối Nơi nhận/chữ ký. Không chỉnh tay những phần này.
- Muốn sửa một file .docx có sẵn của Sở mà giữ nguyên định dạng: dùng skill `docx` (sửa XML), rồi chạy `soanthao kiem-tra` để rà.
- File `.doc` cũ: `soanthao xem-truoc --docx <file.doc>` để chuyển sang `.docx`.
- Văn bản Đảng (chi bộ, đảng ủy) **không** dùng skill này — dùng skill `van-ban-the-thuc` (HD 36).
- Loại không có trong danh sách: đặt `"ten_loai": "BẢN CAM KẾT", "ky_hieu_loai": "CK"`.
