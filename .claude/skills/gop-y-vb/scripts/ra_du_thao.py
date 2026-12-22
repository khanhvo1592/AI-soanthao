# -*- coding: utf-8 -*-
"""Trích chữ và rà cơ học các dự thảo được xin ý kiến (.pdf, .docx).

    python -X utf8 ra_du_thao.py <thu_muc_ra> <file> [<file>...] [--co-quan "Sở Y tế"] [--nam 2027]

Ghi <tên>.txt (có dấu trang) vào thư mục ra; in ra màn hình các điểm cần xem lại:
trang không có lớp chữ, chỗ nhắc cơ quan mình, nhiệm vụ trùng, năm lệch, thời hạn chung chung.
Đây chỉ là gợi ý: phải mở lại bản gốc trước khi đưa vào văn bản góp ý.
"""
import argparse
import difflib
import os
import re
import sys
from collections import Counter


def gon(s):
    return re.sub(r"\s+", " ", s or "").strip()


def doc_pdf(f):
    import pymupdf
    trang, bang = [], []
    with pymupdf.open(f) as d:
        for i, p in enumerate(d, 1):
            trang.append((i, p.get_text()))
            for t in p.find_tables().tables:
                bang += [(i, [gon(c) for c in h]) for h in t.extract()]
    return trang, bang


def doc_docx(f):
    from docx import Document
    d = Document(f)
    bang = [(0, [gon(c.text) for c in h.cells]) for t in d.tables for h in t.rows]
    chu = "\n".join(p.text for p in d.paragraphs)
    return [(0, chu + "\n" + "\n".join(" | ".join(h) for _, h in bang))], bang


def nhiem_vu(bang):
    """Các hàng có số thứ tự ở cột đầu: (trang, stt, tên nhiệm vụ, các cột còn lại)."""
    return [(t, h[0], h[1], h[2:]) for t, h in bang
            if len(h) >= 3 and re.fullmatch(r"\d{1,3}\.?", h[0]) and h[1]]


def ra(ten, trang, bang, co_quan, nam):
    print(f"\n===== {ten}: {len(trang)} trang")
    trong = [t for t, c in trang if len(gon(c)) < 30]
    if trong:
        print("- Trang không có lớp chữ (phải xem ảnh):", trong)
    for t, c in trang:
        c = gon(c)
        if co_quan:
            for m in re.finditer(re.escape(co_quan), c, re.I):
                print(f"- [cơ quan] tr.{t}: …{c[max(0, m.start() - 90):m.end() + 60]}…")
        for m in re.finditer(r"Nghị quyết (?!số )\d+[-/]\S+", c):
            print(f"- [thiếu 'số'] tr.{t}: {m.group()}")
    nv = nhiem_vu(bang)
    if not nv:
        return
    print(f"- Phụ lục: {len(nv)} nhiệm vụ, STT {nv[0][1]}–{nv[-1][1]}")
    so = [int(n[1].strip('.')) for n in nv]
    if so != list(range(so[0], so[0] + len(so))):
        print("- [STT] số thứ tự không liên tục:", so)
    print("- Thời hạn:", dict(Counter(n[3][-1] for n in nv).most_common()))
    for t, s, v, cot in nv:
        if not all(cot):
            print(f"- [ô trống] STT {s} (tr.{t}): {cot}")
        if co_quan and cot and co_quan.lower() in cot[0].lower():
            print(f"- [chủ trì] STT {s}: {v[:120]}")
        if nam and re.search(r"năm (\d{4})", v):
            cu = [y for y in re.findall(r"(?<!tháng \d )năm (\d{4})", v) if int(y) < nam]
            if cu:
                print(f"- [năm lệch] STT {s} nhắc năm {', '.join(cu)}: {v[-110:]}")
    for i, a in enumerate(nv):
        for b in nv[i + 1:]:
            r = difflib.SequenceMatcher(None, a[2].lower(), b[2].lower(), autojunk=False)
            if r.quick_ratio() > 0.6 and r.ratio() > 0.6:
                print(f"- [trùng {r.ratio():.0%}] STT {a[1]} ({a[3][0]}) ~ STT {b[1]} ({b[3][0]})")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("ra")
    p.add_argument("file", nargs="+")
    p.add_argument("--co-quan", default="")
    p.add_argument("--nam", type=int, default=0)
    a = p.parse_args()
    os.makedirs(a.ra, exist_ok=True)
    for f in a.file:
        duoi = os.path.splitext(f)[1].lower()
        if duoi not in (".pdf", ".docx"):
            sys.exit(f"Chưa hỗ trợ {duoi}: {f} (file .doc: chuyển bằng xem_truoc.py --docx)")
        trang, bang = doc_pdf(f) if duoi == ".pdf" else doc_docx(f)
        ten = os.path.splitext(os.path.basename(f))[0]
        with open(os.path.join(a.ra, ten + ".txt"), "w", encoding="utf-8") as g:
            g.write("\n".join(f"--- trang {t}\n{c}" for t, c in trang))
        ra(ten, trang, bang, a.co_quan, a.nam)


if __name__ == "__main__":
    main()
