---
name: van-ban-qppl
description: Kho văn bản quy phạm pháp luật (luật, nghị định, thông tư…) được bổ sung dần, có nguyên văn từng điều để tra cứu và trích dẫn. Dùng khi người dùng đưa file văn bản QPPL và nói "cập nhật nghị định", "thêm văn bản QPPL", "nạp luật/thông tư"; khi cần tra điều khoản, mức phạt, thẩm quyền xử phạt, căn cứ pháp lý; khi soạn hoặc rà văn bản có viện dẫn Nghị định 174/2026/NĐ-CP, Nghị định 15/2020/NĐ-CP hoặc văn bản đã có trong kho.
---

# Kho văn bản quy phạm pháp luật

- `kho/danh-muc.json`: danh mục, tình trạng hiệu lực, quan hệ với văn bản khác, tình trạng đối chiếu.
- `kho/<số>.md`: nguyên văn (Chương `##`, Mục `###`, Điều `####`).
- `kho/<số>.ghi-chu.md`: điểm cần nhớ khi áp dụng (nếu có).

## Tra cứu

```
python .claude/skills/van-ban-qppl/scripts/qppl.py ds
python .claude/skills/van-ban-qppl/scripts/qppl.py tra 174/2026 --muc-luc
python .claude/skills/van-ban-qppl/scripts/qppl.py tra 174/2026 --dieu 95,104
python .claude/skills/van-ban-qppl/scripts/qppl.py tra --tim "mạng xã hội"
```

- Đọc nguyên văn điều trước khi viện dẫn điểm, khoản, mức tiền; không viện dẫn từ trí nhớ hay từ ghi chú.
- Kho mâu thuẫn với tài liệu tham khảo của skill khác thì theo nguyên văn trong kho và báo người dùng.
- Văn bản chưa có trong kho: nói rõ là chưa có, đề nghị người dùng đưa file.
- Kho không tự biết văn bản đã bị sửa đổi sau ngày nạp. Việc quan trọng (xử phạt, giám định) thì kiểm lại hiệu lực.

## Thêm văn bản

1. Đọc file để lấy số, ngày ban hành, ngày hiệu lực, trích yếu và điều khoản thi hành. File `.doc` thì chuyển sang `.docx` bằng `xem_truoc.py` của skill `soan-van-ban-so`; PDF quét ảnh thì cần thêm bản Word.
2. Nạp:
   ```
   python .claude/skills/van-ban-qppl/scripts/qppl.py nap <file.docx> --loai "Nghị định" --so 174/2026/NĐ-CP --ngay 15/05/2026 --hieu-luc 01/07/2026 --co-quan "Chính phủ" --trich-yeu "Quy định …"
   ```
3. Kiểm: đủ số điều; bảng và công thức không vỡ (sửa tay trong `.md`); có bản PDF ký số thì đối chiếu, nhất là mức tiền, thời hạn, số điều được dẫn chiếu.
4. Trong `danh-muc.json`, ghi `quan_he` (thay thế, bãi bỏ, sửa đổi văn bản nào, theo khoản nào) và `doi_chieu`. Văn bản cũ có trong kho bị ảnh hưởng thì sửa `tinh_trang` của nó.
5. Nếu cần, viết `kho/<số>.ghi-chu.md`: phạm vi, điều hay dùng, thẩm quyền của Sở, điểm chuyển tiếp. Mỗi ý kèm điều, khoản.
6. Tìm trong kho mã những chỗ còn viện dẫn văn bản cũ và cập nhật.

Chỉ nạp văn bản QPPL đã ban hành công khai. Dự thảo, công văn, văn bản nội bộ hoặc có độ mật thì không đưa vào đây vì kho mã là công khai. Không đưa file gốc (.docx, .pdf) vào kho.
