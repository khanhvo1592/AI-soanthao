# -*- coding: utf-8 -*-
"""Đối chiếu bản Rust (`soanthao tao`) với bản Python (`tao_van_ban.py`).

Với mỗi spec JSON: dựng .docx bằng cả hai bản, cho MS Word xuất PDF, rồi so
số trang, chữ và điểm ảnh từng trang. Cần Windows + MS Word + pywin32 + pymupdf.

Dùng (ở thư mục gốc kho, sau `cargo build -p vanban-cli`):
    python -X utf8 cong-cu/doi_chieu.py                       # mọi vi-du/*.json
    python -X utf8 cong-cu/doi_chieu.py a.json b.json --ho-so cau-hinh.json --ra D:/tam/doi-chieu

Kết quả mong đợi: số trang bằng nhau, chữ GIỐNG, điểm ảnh lệch rất nhỏ
(vài trăm trên ~1 triệu là chênh khoảng cách chữ dưới 1 điểm ảnh ở dòng căn đều).
"""
import argparse, difflib, glob, os, subprocess, sys, tempfile

GOC = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCRIPTS = os.path.join(GOC, ".claude", "skills", "soan-van-ban-so", "scripts")
sys.path.insert(0, SCRIPTS)


def tim_soanthao():
    for b in ("release", "debug"):
        p = os.path.join(GOC, "target", b, "soanthao.exe")
        if os.path.exists(p):
            return p
    sys.exit("Chưa có soanthao.exe — chạy: cargo build -p vanban-cli")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("spec", nargs="*", help="file spec JSON (mặc định: vi-du/*.json của skill)")
    ap.add_argument("--ho-so", help="hồ sơ cơ quan cho bản Rust; bản Python luôn đọc cau-hinh.json ở thư mục dữ liệu")
    ap.add_argument("--ra", help="thư mục chứa kết quả (mặc định: thư mục tạm)")
    a = ap.parse_args()

    import pymupdf, xem_truoc  # noqa: E402  (cần pywin32 + pymupdf)

    specs = a.spec or sorted(glob.glob(os.path.join(GOC, ".claude", "skills", "soan-van-ban-so", "vi-du", "*.json")))
    ra = a.ra or tempfile.mkdtemp(prefix="doi-chieu-")
    for d in ("py", "rs"):
        os.makedirs(os.path.join(ra, d), exist_ok=True)
    st = tim_soanthao()
    loi = 0
    for sp in specs:
        ten = os.path.splitext(os.path.basename(sp))[0]
        pdf = {}
        for b in ("py", "rs"):
            docx = os.path.join(ra, b, ten + ".docx")
            if b == "py":
                lenh = [sys.executable, "-X", "utf8", os.path.join(SCRIPTS, "tao_van_ban.py"), sp, docx]
            else:
                lenh = [st, "tao", sp, docx] + (["--ho-so", a.ho_so] if a.ho_so else [])
            subprocess.run(lenh, check=True, capture_output=True)
            out = os.path.join(ra, b, ten + ".pdf")
            xem_truoc.word_export(docx, out, 17)
            pdf[b] = pymupdf.open(out)
        p, r = pdf["py"], pdf["rs"]
        print(f"{ten}: trang py={p.page_count} rs={r.page_count}")
        loi += p.page_count != r.page_count
        for i in range(min(p.page_count, r.page_count)):
            tp, tr = p[i].get_text(), r[i].get_text()
            ap_, ar = (x[i].get_pixmap(dpi=100, colorspace=pymupdf.csGRAY).samples for x in (p, r))
            khac = sum(1 for x, y in zip(ap_, ar) if abs(x - y) > 64) if len(ap_) == len(ar) else -1
            print(f"  trang {i + 1}: chữ {'GIỐNG' if tp == tr else 'KHÁC'}; điểm ảnh lệch = {khac}/{len(ap_)}")
            if tp != tr:
                loi += 1
                for d in list(difflib.unified_diff(tp.splitlines(), tr.splitlines(), lineterm="", n=0))[:12]:
                    print("    " + d)
    print(f"\nKết quả ở: {ra}")
    sys.exit(1 if loi else 0)


if __name__ == "__main__":
    main()
