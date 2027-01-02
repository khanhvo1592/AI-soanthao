# Bàn giao: ứng dụng soạn thảo văn bản hành chính

Tài liệu để người hoặc AI khác đọc là viết tiếp được. Cập nhật lần cuối: 02/01/2027.

**Đọc mục 6 (dữ liệu riêng) trước khi đụng vào bất cứ thứ gì.**

---

## 1. Ứng dụng là gì

Ứng dụng giúp cán bộ, công chức soạn văn bản hành chính đúng thể thức **NĐ 30/2020/NĐ-CP**: công văn, quyết định, tờ trình, kế hoạch, báo cáo… và kết luận giám định tư pháp. Người dùng nhập nội dung (hoặc nhờ AI soạn), ứng dụng dựng file Word đúng thể thức, rà lỗi thể thức, xem trước bằng MS Word, và so sánh hai bản văn bản.

Người dùng đầu tiên là một Sở ở cấp tỉnh/thành, nhưng **mục tiêu là cơ quan nào cũng dùng được**, chia sẻ công khai trên GitHub: https://github.com/khanhvo1592/AI-soanthao

## 2. Các quyết định đã chốt

| Vấn đề | Quyết định |
|---|---|
| Phạm vi | Dùng được cho **mọi cơ quan** ngay từ đầu: không ghi cứng tên cơ quan, người ký trong mã; tất cả nằm trong **hồ sơ cơ quan** (`cau-hinh.json`) |
| Ngôn ngữ | **Rust** |
| Giao diện | **Tauri 2**, dùng lại `app/ui/index.html` |
| AI | Hiện gọi Claude CLI (`claude -p`) như bản trước; lộ trình nhiều nhà cung cấp vẫn giữ: Claude, Ollama, Gemini, chuẩn OpenAI, và chế độ không AI. AI chỉ trả về nội dung (JSON có kiểm tra); thể thức luôn do bộ sinh .docx lo |
| Phân phối | Kho GitHub công khai, bộ cài trên GitHub Releases |
| Định dạng spec | **Giữ nguyên** định dạng spec JSON cũ để dùng lại file đã soạn |
| **Chưa chốt** | Giấy phép: MIT hay GPL-3.0 (cần trước khi phát hành) |

Quy ước nội dung văn bản người dùng đã yêu cầu: trong trích yếu và nội dung, ngày tháng viết dạng `dd/mm/yyyy`; dòng địa danh, ngày tháng ở đầu văn bản viết đầy đủ theo NĐ 30; ngày ban hành ở các dòng "Căn cứ …;" đầu văn bản viết dài ("ngày 24 tháng 6 năm 2026", chốt 22/12/2026). Riêng kết luận giám định tư pháp viết ngày dài ("ngày 03 tháng 7 năm 2026").

## 3. Lộ trình và tiến độ

| Giai đoạn | Thời gian dự kiến | Trạng thái |
|---|---|---|
| GĐ 0. Dọn kho để công khai | 21/12/2026 | ✅ Xong |
| GĐ 1. Lõi Rust | 04/01 – 28/02/2027 | ✅ Xong sớm: `vanban-core`, `vanban-docx`, `vanban-kiemtra`, xem trước Word, lệnh `soanthao` |
| GĐ 2. Ứng dụng Tauri 2 | 01/03 – 15/04/2027 | ✅ Xong sớm: `app/` dùng lại giao diện HTML |
| GĐ 3. Nhiều mô hình AI (`vanban-ai`) | 16/04 – 31/05/2027 | 🔶 Một phần: đã có Claude CLI, kho văn phong; chưa có Ollama/Gemini/OpenAI, keyring, che dữ liệu cá nhân |
| GĐ 4. Phát hành v2.0 (Actions, Releases, tự cập nhật) | 06/2027 | 🔶 Đóng gói Inno Setup đã chuyển sang bản Rust; Actions/Releases/tự cập nhật chưa làm |
| GĐ 5. Mở rộng (đủ loại văn bản NĐ 30, văn bản Đảng HD 36, kho căn cứ pháp lý) | từ 07/2027 | Chưa làm |

Bản Python cũ nằm ở `legacy/python/` để tham khảo, phần mềm đang chạy không gọi Python.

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
│  ├─ vanban-docx/               sinh .docx: tự ghi WordprocessingML + zip
│  ├─ vanban-kiemtra/            đọc .docx, rà thể thức, so sánh văn bản
│  ├─ vanban-word/               MS Word COM, PDF → PNG, mở file, chọn thư mục
│  ├─ vanban-ai/                 đường dẫn dữ liệu, kho văn phong, gọi Claude CLI
│  └─ vanban-cli/                lệnh `soanthao`
├─ app/
│  ├─ ui/index.html              giao diện soạn thảo
│  └─ src-tauri/                 ứng dụng Tauri 2 (`SoanThaoVanBan.exe`)
├─ cau-hinh.mau.json             hồ sơ cơ quan mẫu công khai ("Sở Y tỉnh X")
├─ .claude/skills/soan-van-ban-so/   skill cho Claude: SKILL.md, vi-du, references
├─ .claude/skills/van-ban-qppl/  kho văn bản QPPL bổ sung dần: scripts/qppl.py (nap, ds, tra), kho/*.md, kho/danh-muc.json
├─ dong-goi/                     đóng gói bản Rust + Inno Setup (build.ps1)
├─ trang-web/                    trang giới thiệu (GitHub Pages), đăng bằng .github/workflows/trang-web.yml
├─ legacy/python/                bản Python cũ, không còn được phần mềm gọi
└─ (không có trong kho, xem mục 6) cau-hinh.json, mau/, van-ban/, thu/, kho-van-phong/, GiamDinh/, mau-giam-dinh/, YC_CCTT/
```

## 5. Chạy, kiểm thử

Máy phát triển: Windows 10, Rust 1.99, Node 24, MS Word, WebView2.

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets
cargo build --release -p vanban-cli -p soan-thao-van-ban

.\target\release\soanthao.exe kiem-spec .claude\skills\soan-van-ban-so\vi-du\quyet_dinh.json
.\target\release\soanthao.exe tao .claude\skills\soan-van-ban-so\vi-du\cong_van.json cong_van.docx --ho-so cau-hinh.mau.json
.\target\release\soanthao.exe kiem-tra cong_van.docx
.\target\release\soanthao.exe xem-truoc cong_van.docx
.\target\release\soanthao.exe so-sanh ban-cu.json ban-moi.json
```

Trên giao diện, tab **Xem** có nút **So sánh văn bản**: đối chiếu bản đang soạn với một file `.json` / `.docx` đã lưu, hiện đoạn thêm, bớt và sửa.

**Chạy giao diện:** nháy đúp `Mo giao dien soan thao.bat`, hoặc `cargo run -p soan-thao-van-ban`. Bản cài: `%LOCALAPPDATA%\Programs\SoanThaoVanBan\SoanThaoVanBan.exe`, dữ liệu trỏ về thư mục ghi trong `%APPDATA%\SoanThaoVanBan\vi-tri.json`.

## 6. Dữ liệu riêng — quy tắc bắt buộc

Kho là **công khai**. Thư mục làm việc trên máy người dùng có dữ liệu thật: họ tên lãnh đạo, công văn nội bộ, **hồ sơ giám định tư pháp có dữ liệu cá nhân và tài liệu tố tụng**.

- `.gitignore` đã chặn: `cau-hinh.json`, `mau/`, `van-ban/`, `thu/`, `kho-van-phong/`, `GiamDinh/`, `mau-giam-dinh/`, `YC_CCTT/`, `_xem*/`, `_pdf/`, `dong-goi/build|dist|Output/`, `target/`, `index_cu.html`. **Không bỏ dòng nào.**
- Không bao giờ chép nội dung từ các thư mục trên vào file trong kho (ví dụ, phép thử, tài liệu). Ví dụ mới dùng tên giả: Nguyễn Văn A, Trần Văn B, Lê Thị C, Phạm Thị D, "Sở Y tỉnh X".
- Không ghi số quyết định trưng cầu, số công văn của cơ quan tố tụng, tên đối tượng giám định vào kho.
- Trước mỗi lần đẩy lên GitHub: `git add -A --dry-run` để xem danh sách file, rồi rà tên người, số điện thoại, email, khóa API, số hồ sơ vụ việc.
- **Bộ cài cũ `SoanThaoVanBan-Setup-1.0.0.exe` có tài liệu vụ việc giám định bên trong — không được đăng lên Releases.** Phải dựng lại từ mã đã làm sạch.

## 7. Ghi chú kỹ thuật quan trọng

**Bộ sinh .docx (`vanban-docx`):**
- Tự ghi XML thay vì dùng `docx-rs` để khớp từng chi tiết. Đơn vị: cm → EMU (`trunc(cm*360000)`) → twips (`/635`, **làm tròn kiểu ngân hàng** `round_ties_even`).
- `compatibilityMode` = 14, để Word dàn trang ổn định.
- Bảng bố cục (phần đầu, chữ ký): không viền, độ rộng cố định, lề ô 57 twips; bảng phần đầu thụt -0,3 cm; kết luận giám định thụt -1,2 cm.
- Trang 1 không đánh số: `titlePg` và không có đầu trang riêng cho trang đầu.
- Đánh số trang: `cau_hinh.so_trang` (`SoTrang` trong `spec.rs`), mặc định theo NĐ 30; số ở chân trang thì ghi `footer1.xml` thay `header1.xml`. Giao diện (Chèn > Số trang) chỉ lưu điểm khác mặc định; `ST_MAC_DINH` bên JS phải khớp `SoTrang::default`.
- Đoạn có chữ cuối cùng của thân văn bản luôn `keepNext` để khối chữ ký không nằm lẻ một trang.
- Cùng đầu vào cho ra cùng byte (có phép thử).
- Gắn `lang vi-VN`.
- Phụ lục (`phu_luc` trong spec): mỗi phụ lục một section sau chữ ký, số trang đánh lại từ 1, trang đầu không hiện số; đánh số La Mã khi có từ hai phụ lục; dòng "(Kèm theo …)" ghép ở `the_thuc::kem_theo` (giao diện có bản JS `kemTheo`, sửa thì sửa cả hai).
- Trang ngang (`"ngang": true` ở bảng hoặc phụ lục): section ngang riêng, số trang chạy tiếp, đề mục ngay trước đi cùng bảng, cột giãn kín trang. Bảng ngang ở cuối văn bản thì chữ ký nằm luôn trên trang ngang.

**Kiểm tra (`vanban-kiemtra`):** `phu_luc.rs` rà phụ lục, `vien_dan.rs` rà viện dẫn (lần đầu đủ thành phần, lần sau chỉ loại và số ký hiệu; luật, pháp lệnh chỉ ghi tên). Viện dẫn chỉ là cảnh báo vì dò bằng mẫu chữ, có thể nhầm; bỏ qua với kết luận giám định.

**Giao diện và lệnh (`app/`):**
- `goi_api` chạy ở luồng riêng (`spawn_blocking`), không giữ luồng vẽ cửa sổ. Lệnh chờ lâu (Word, AI, hộp thoại) không giữ khóa `du_lieu`; `xem-word` nhớ ảnh lần gần nhất nếu .docx không đổi. Kiểm tra thể thức (`/api/kiem-tra`) không dùng Word.
- `vanban-word`: mỗi lúc một bản Word, đóng ở luồng nền; chương trình gọi `cho_word_dong()` trước khi thoát.
- Hoàn tác, làm lại dùng lịch sử riêng (`LS` trong `index.html`), không dùng `execCommand("undo")`. Mã nào sửa trang hoặc `S` phải gọi `daSua()` sau khi sửa xong thì mới thành một bước hoàn tác.

**Gộp spec với hồ sơ:** spec ghi rõ thì spec thắng; thiếu thì lấy hồ sơ (`VanBanDay::tu_spec`). Dòng thẩm quyền quyết định = `thu_truong` + `co_quan_kl`; tiêu đề xác nhận giám định = "XÁC NHẬN CỦA " + `co_quan_kl`.

## 8. Việc tiếp theo (theo thứ tự)

1. **GĐ 3 — nhiều nhà cung cấp AI**: trait chung; Ollama + chuẩn OpenAI; Gemini; JSON có schema, sai thì hỏi lại tối đa 2 lần; khóa API lưu Windows Credential Manager (`keyring`); che dữ liệu cá nhân trước khi gửi; cảnh báo văn bản Mật. So sánh văn bản đã có trên CLI và giao diện.
2. GĐ 4: GitHub Actions dựng bộ cài trên `windows-latest`, Releases, tự cập nhật, README tiếng Việt, chốt giấy phép.
3. Chú thích cuối trang (footnote): người dùng cần, NĐ 30 không quy định (chỉ văn bản hợp nhất dùng), chưa làm.
4. GĐ 5: đủ loại văn bản NĐ 30, văn bản Đảng HD 36, kho căn cứ pháp lý.
