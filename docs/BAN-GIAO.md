# Bàn giao: ứng dụng soạn thảo văn bản hành chính

Tài liệu để người hoặc AI khác đọc là viết tiếp được. Cập nhật lần cuối: 22/12/2026.

**Đọc mục 6 (dữ liệu riêng) trước khi đụng vào bất cứ thứ gì.**

---

## 1. Ứng dụng là gì

Ứng dụng giúp cán bộ, công chức soạn văn bản hành chính đúng thể thức **NĐ 30/2020/NĐ-CP**: công văn, quyết định, tờ trình, kế hoạch, báo cáo… và kết luận giám định tư pháp. Người dùng nhập nội dung (hoặc nhờ AI soạn), ứng dụng dựng file Word đúng thể thức, rà lỗi thể thức, xem trước bằng MS Word.

Người dùng đầu tiên là một Sở ở cấp tỉnh/thành, nhưng **mục tiêu là cơ quan nào cũng dùng được**, chia sẻ công khai trên GitHub: https://github.com/khanhvo1592/AI-soanthao

## 2. Các quyết định đã chốt

| Vấn đề | Quyết định |
|---|---|
| Phạm vi | Dùng được cho **mọi cơ quan** ngay từ đầu: không ghi cứng tên cơ quan, người ký trong mã; tất cả nằm trong **hồ sơ cơ quan** (`cau-hinh.json`) |
| Ngôn ngữ | **Viết lại bằng Rust** (bản hiện dùng là Python) |
| Giao diện | **Tauri 2**, dùng lại `index.html` hiện có |
| AI | Nhiều nhà cung cấp: **Claude, Ollama (Gemma, Qwen…), Gemini, dịch vụ chuẩn OpenAI**, và chế độ **không AI**. AI chỉ trả về nội dung (JSON có kiểm tra); thể thức luôn do bộ sinh .docx lo |
| Phân phối | Kho GitHub công khai, bộ cài trên GitHub Releases |
| Định dạng spec | **Giữ nguyên** định dạng spec JSON của bản Python để dùng lại file cũ |
| Chuyển đổi | Bản Python vẫn là bản dùng hằng ngày đến khi bản Rust theo kịp; đối chiếu từng bước |
| **Chưa chốt** | Giấy phép: MIT hay GPL-3.0 (cần trước khi phát hành) |

Quy ước nội dung văn bản người dùng đã yêu cầu: trong trích yếu và nội dung, ngày tháng viết dạng `dd/mm/yyyy`; dòng địa danh, ngày tháng ở đầu văn bản viết đầy đủ theo NĐ 30; ngày ban hành ở các dòng "Căn cứ …;" đầu văn bản viết dài ("ngày 24 tháng 6 năm 2026", chốt 22/12/2026). Riêng kết luận giám định tư pháp viết ngày dài ("ngày 03 tháng 7 năm 2026").

## 3. Lộ trình và tiến độ

| Giai đoạn | Thời gian dự kiến | Trạng thái |
|---|---|---|
| GĐ 0. Dọn kho để công khai | 21/12/2026 | ✅ Xong |
| GĐ 1. Lõi Rust | 04/01 – 28/02/2027 | 🔶 Đang làm: xong `vanban-core`, `vanban-docx`, lệnh `tao`; còn `vanban-kiemtra`, xem trước |
| GĐ 2. Ứng dụng Tauri 2 | 01/03 – 15/04/2027 | Chưa làm |
| GĐ 3. Nhiều mô hình AI (`vanban-ai`) | 16/04 – 31/05/2027 | Chưa làm |
| GĐ 4. Phát hành v2.0 (Actions, Releases, tự cập nhật, bỏ bản Python) | 06/2027 | Chưa làm |
| GĐ 5. Mở rộng (đủ loại văn bản NĐ 30, văn bản Đảng HD 36, kho căn cứ pháp lý) | từ 07/2027 | Chưa làm |

### Lịch sử commit

| Commit | Nhánh | Nội dung |
|---|---|---|
| `306c95a` | main | GĐ 0: khởi tạo kho, `.gitignore` chặn dữ liệu riêng, hồ sơ mẫu, thay tên thật bằng tên mẫu |
| `667a5b8` | main | Cargo workspace, `vanban-core`, lệnh `soanthao kiem-spec` |
| `401bf1d` | main | `vanban-docx` + lệnh `soanthao tao` — đã gộp qua PR #1 (https://github.com/khanhvo1592/AI-soanthao/pull/1) |

## 4. Cấu trúc kho

```text
AI-soanthao/
├─ Cargo.toml                    workspace Rust (edition 2024, rust-version 1.85)
├─ crates/
│  ├─ vanban-core/               spec JSON, hồ sơ cơ quan, quy tắc thể thức (không phụ thuộc Word)
│  │  ├─ src/hoso.rs             HoSoCoQuan: đọc cau-hinh.json, trường rỗng lấy hồ sơ mẫu
│  │  ├─ src/spec.rs             Spec, LoaiVanBan (15 loại), Khoi, Bang, TrinhBay
│  │  ├─ src/the_thuc.rs         VanBanDay (spec + hồ sơ), số ký hiệu, ngày tháng, nơi nhận, cú pháp dòng
│  │  └─ tests/vi_du.rs          đọc vi-du/*.json, so với kết quả bản Python
│  ├─ vanban-docx/               sinh .docx: tự ghi WordprocessingML + zip
│  │  ├─ src/mo_hinh.rs          Doan, DoanChu, Bang; quy đổi cm/pt → twips như python-docx
│  │  ├─ src/van_ban.rs          bố cục văn bản thường
│  │  ├─ src/giam_dinh.rs        bố cục kết luận / ghi nhận giám định
│  │  ├─ src/goi.rs              đóng gói các phần của file .docx
│  │  └─ tests/dung_vi_du.rs
│  └─ vanban-cli/                lệnh `soanthao`
├─ cong-cu/doi_chieu.py          đối chiếu Rust với Python bằng MS Word (mục 5)
├─ cau-hinh.mau.json             hồ sơ cơ quan mẫu công khai ("Sở Y tỉnh X")
├─ .claude/skills/soan-van-ban-so/   BẢN PYTHON ĐANG DÙNG + skill cho Claude
│  ├─ SKILL.md                   cú pháp spec, cú pháp dòng nội dung (đọc kỹ)
│  ├─ scripts/tao_van_ban.py     sinh .docx (bản gốc để đối chiếu)
│  ├─ scripts/kiem_tra.py        rà thể thức  ← cần chuyển sang Rust tiếp theo
│  ├─ scripts/xem_truoc.py       Word COM → PDF/PNG, .doc → .docx
│  ├─ scripts/cau_hinh.py        đường dẫn dữ liệu, hồ sơ cơ quan mặc định
│  ├─ scripts/hoc_mau.py         lập chỉ mục văn bản mẫu cho AI học văn phong
│  ├─ scripts/giao_dien/         server.py (HTTP cục bộ), index.html (giao diện), ai.py (gọi `claude -p`)
│  ├─ references/                the-thuc-nd30.md, thong-le-so.md, ket-luan-giam-dinh.md
│  └─ vi-du/*.json               spec mẫu (tên người đều là tên giả)
├─ .claude/skills/van-ban-qppl/  kho văn bản QPPL bổ sung dần: scripts/qppl.py (nap, ds, tra), kho/*.md, kho/danh-muc.json
├─ dong-goi/                     đóng gói bản Python: PyInstaller + Inno Setup (build.ps1, app.py)
├─ .claude/launch.json           chạy giao diện Python ở cổng 8766 để thử
└─ (không có trong kho, xem mục 6) cau-hinh.json, mau/, van-ban/, thu/, kho-van-phong/, GiamDinh/, mau-giam-dinh/
```

## 5. Chạy, kiểm thử, đối chiếu

Máy phát triển: Windows 10, Rust 1.99, Node 24, Python 3.12 (python-docx, pywin32, pymupdf, docxtpl), MS Word (không có LibreOffice).

```powershell
cargo test --workspace                     # 19 phép thử, phải qua hết
cargo clippy --workspace --all-targets     # phải không có cảnh báo
cargo build --release -p vanban-cli        # ra target\release\soanthao.exe (~3 MB)

.\target\release\soanthao.exe kiem-spec .claude\skills\soan-van-ban-so\vi-du\quyet_dinh.json
.\target\release\soanthao.exe tao .claude\skills\soan-van-ban-so\vi-du\cong_van.json cong_van.docx --ho-so cau-hinh.mau.json

python -X utf8 .claude\skills\soan-van-ban-so\scripts\kiem_tra.py cong_van.docx    # rà thể thức (bản Python)
python -X utf8 cong-cu\doi_chieu.py --ho-so cau-hinh.mau.json                       # đối chiếu Rust ↔ Python
```

**Cách xác nhận bản Rust đúng:** dựng cùng spec bằng cả hai bản → MS Word xuất PDF → so số trang, chữ, điểm ảnh từng trang (`cong-cu/doi_chieu.py`). Kết quả hiện tại với 7 văn bản: số trang bằng nhau, chữ giống hệt; điểm ảnh lệch 0–2 ở tờ trình, kế hoạch, giám định; 237 (công văn) và 1.075 (quyết định) trên ~967.590. Phần lệch là khoảng cách chữ dưới 1 điểm ảnh ở dòng căn đều, không thấy bằng mắt. Nghi do bản Rust gắn `lang vi-VN` (python-docx để `en-US`); đã chọn giữ `vi-VN`.

**Chạy giao diện Python:** nháy đúp `Mo giao dien soan thao.bat` (cổng 8765), hoặc dùng cấu hình `giao-dien-soan-thao` trong `.claude/launch.json` (cổng 8766). Bản cài: `%LOCALAPPDATA%\Programs\SoanThaoVanBan\SoanThaoVanBan.exe`, dữ liệu trỏ về thư mục ghi trong `%APPDATA%\SoanThaoVanBan\vi-tri.json`, nhật ký ở `%LOCALAPPDATA%\SoanThaoVanBan\nhat-ky.txt`.

## 6. Dữ liệu riêng — quy tắc bắt buộc

Kho là **công khai**. Thư mục làm việc trên máy người dùng có dữ liệu thật: họ tên lãnh đạo, công văn nội bộ, **hồ sơ giám định tư pháp có dữ liệu cá nhân và tài liệu tố tụng**.

- `.gitignore` đã chặn: `cau-hinh.json`, `mau/`, `van-ban/`, `thu/`, `kho-van-phong/`, `GiamDinh/`, `mau-giam-dinh/`, `_xem*/`, `_pdf/`, `dong-goi/build|dist|Output/`, `target/`, `index_cu.html`. **Không bỏ dòng nào.**
- Không bao giờ chép nội dung từ các thư mục trên vào file trong kho (ví dụ, phép thử, tài liệu). Ví dụ mới dùng tên giả: Nguyễn Văn A, Trần Văn B, Lê Thị C, Phạm Thị D, "Sở Y tỉnh X".
- Không ghi số quyết định trưng cầu, số công văn của cơ quan tố tụng, tên đối tượng giám định vào kho.
- Trước mỗi lần đẩy lên GitHub: `git add -A --dry-run` để xem danh sách file, rồi rà tên người, số điện thoại, email, khóa API, số hồ sơ vụ việc.
- **Bộ cài cũ `SoanThaoVanBan-Setup-1.0.0.exe` có tài liệu vụ việc giám định bên trong — không được đăng lên Releases.** Phải dựng lại từ mã đã làm sạch.

## 7. Ghi chú kỹ thuật quan trọng

**Bộ sinh .docx (`vanban-docx`):**
- Tự ghi XML thay vì dùng `docx-rs` để khớp từng chi tiết. Đơn vị: cm → EMU (`trunc(cm*360000)`) → twips (`/635`, **làm tròn kiểu ngân hàng** `round_ties_even`) — đúng như python-docx. Độ rộng và thụt lề bảng bố cục dùng `trunc(cm*567)` như bản Python.
- `compatibilityMode` = 14 như python-docx, để Word dàn trang giống nhau.
- Bảng bố cục (phần đầu, chữ ký): không viền, độ rộng cố định, lề ô 57 twips; bảng phần đầu thụt -0,3 cm (tràn lề như mẫu của Sở); kết luận giám định thụt -1,2 cm.
- Bảng số liệu: lưới cột chia đều vùng chữ (như python-docx), độ rộng ô lấy theo `do_rong`.
- Trang 1 không đánh số: `titlePg` và không có đầu trang riêng cho trang đầu.
- Đoạn có chữ cuối cùng của thân văn bản luôn `keepNext` để khối chữ ký không nằm lẻ một trang.
- Cùng đầu vào cho ra cùng byte (có phép thử).

**Gộp spec với hồ sơ:** spec ghi rõ thì spec thắng; thiếu thì lấy hồ sơ (`VanBanDay::tu_spec`). Dòng thẩm quyền quyết định = `thu_truong` + `co_quan_kl`; tiêu đề xác nhận giám định = "XÁC NHẬN CỦA " + `co_quan_kl`.

**Lỗi đã biết ở bản Python 1.0** (sửa khi làm Tauri):
- Trình khởi chạy tìm cổng 8765–8789; thấy cổng nào trả `/api/ping` là "SoanThaoVanBan" thì tưởng chính nó đang chạy và chỉ mở cửa sổ trỏ vào đó, kể cả khi đó là máy chủ thử nghiệm.
- Tắt rồi mở lại ngay đôi khi mất cửa sổ (Edge cũ chưa tắt hẳn).

**Còn ghi cứng trong bản Python** (bản Rust đã lấy từ hồ sơ): `DEFAULT` và giá trị mặc định "THÀNH PHỐ CẦN THƠ" trong `tao_van_ban.py`.

## 8. Việc tiếp theo (theo thứ tự)

1. **`crates/vanban-kiemtra`**: chuyển `kiem_tra.py` (172 dòng) sang Rust. Đọc .docx bằng `zip` + `quick-xml`; kiểm quốc hiệu/tiêu ngữ, số ký hiệu, địa danh ngày tháng, trích yếu, nơi nhận, quyền hạn ký, cỡ chữ và căn đều phần nội dung, số trang, dấu kết thúc `./.`, 8 mục bắt buộc của kết luận giám định. Thêm lệnh `soanthao kiem-tra <file.docx>`. Đối chiếu: cùng file → cùng danh sách LỖI/CẢNH BÁO như `kiem_tra.py`.
2. **Xem trước PDF và mở .doc** trong Rust: crate `windows` gọi Word COM (`Documents.Open`, `SaveAs2` FileFormat 17 = PDF, 16 = docx). Lệnh `soanthao xem-truoc`.
3. Đổi skill `soan-van-ban-so` sang gọi `soanthao.exe` khi Rust theo kịp; chuyển script Python vào `legacy/`.
4. **GĐ 2 — Tauri 2** trong `app/`: dùng lại `scripts/giao_dien/index.html`; thay các API HTTP của `server.py` (`/api/danh-sach`, `/api/mo`, `/api/luu`, `/api/xuat`, `/api/xem-word`, `/api/cau-hinh`, `/api/kho*`, `/api/ai/*`) bằng lệnh Tauri; trình thiết lập lần đầu; nhập/xuất hồ sơ cơ quan.
5. **GĐ 3 — `crates/vanban-ai`**: trait nhà cung cấp chung; Ollama + chuẩn OpenAI dùng chung bộ kết nối; Claude, Gemini riêng; JSON có schema, sai thì hỏi lại tối đa 2 lần; khóa API lưu Windows Credential Manager (`keyring`); che dữ liệu cá nhân trước khi gửi; cảnh báo văn bản Mật. Lời nhắc hệ thống tham khảo `scripts/giao_dien/ai.py`.
6. GĐ 4: GitHub Actions dựng bộ cài trên `windows-latest`, Releases, tự cập nhật, README tiếng Việt, chốt giấy phép.
