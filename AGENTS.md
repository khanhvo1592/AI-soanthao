# Hướng dẫn cho AI làm việc trong kho này

Ứng dụng soạn thảo văn bản hành chính đúng thể thức NĐ 30/2020/NĐ-CP, đang chuyển từ Python sang Rust + Tauri 2.

**Đọc `docs/BAN-GIAO.md` trước khi làm**: quyết định đã chốt, tiến độ, cấu trúc kho, cách chạy và đối chiếu, việc tiếp theo.

Quy tắc bắt buộc:
- Kho công khai. Không đưa vào kho bất cứ thứ gì từ `cau-hinh.json`, `mau/`, `van-ban/`, `thu/`, `kho-van-phong/`, `GiamDinh/`, `mau-giam-dinh/`, `YC_CCTT/` (dữ liệu thật, có hồ sơ giám định tư pháp). Ví dụ dùng tên giả ("Nguyễn Văn A", "Sở Y tỉnh X"). Không bỏ dòng nào trong `.gitignore`.
- Giữ nguyên định dạng spec JSON (xem `.claude/skills/soan-van-ban-so/SKILL.md`).
- Không ghi cứng tên cơ quan, người ký trong mã: lấy từ hồ sơ cơ quan (`HoSoCoQuan`).
- Thay đổi bộ sinh .docx phải đối chiếu với bản Python bằng `cong-cu/doi_chieu.py`; `cargo test --workspace` và `cargo clippy --workspace --all-targets` phải sạch.
- Viết tên hàm, biến, chú thích và thông báo bằng tiếng Việt như mã hiện có.
- Trong nội dung văn bản, ngày tháng viết `dd/mm/yyyy`, trừ dòng địa danh ngày tháng ở đầu văn bản, ngày ban hành ở các dòng "Căn cứ …;" đầu văn bản (viết dài) và kết luận giám định.
