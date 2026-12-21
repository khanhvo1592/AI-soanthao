# -*- coding: utf-8 -*-
"""Xuất .docx/.doc -> PDF (bằng MS Word) và ảnh PNG từng trang để xem trước.

Dùng:  python xem_truoc.py <file.docx> [thu_muc_ra] [dpi]
Cũng dùng để chuyển .doc -> .docx:  python xem_truoc.py --docx <file.doc>
"""
import os, sys
import win32com.client
import pymupdf


def word_export(src, dst, fmt):
    w = win32com.client.DispatchEx("Word.Application"); w.Visible = False; w.DisplayAlerts = 0
    try:
        d = w.Documents.Open(os.path.abspath(src), ReadOnly=True, AddToRecentFiles=False)
        d.SaveAs2(os.path.abspath(dst), FileFormat=fmt); d.Close(False)
    finally:
        w.Quit()
    return dst


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) >= 3 and sys.argv[1] == "--docx":
        src = sys.argv[2]; print(word_export(src, os.path.splitext(src)[0] + ".docx", 16)); sys.exit()
    src = sys.argv[1]
    out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(os.path.abspath(src)), "_xem_truoc")
    dpi = int(sys.argv[3]) if len(sys.argv) > 3 else 90
    os.makedirs(out, exist_ok=True)
    base = os.path.splitext(os.path.basename(src))[0]
    pdf = word_export(src, os.path.join(out, base + ".pdf"), 17)
    doc = pymupdf.open(pdf)
    for i, page in enumerate(doc):
        png = os.path.join(out, f"{base}_trang{i + 1}.png")
        page.get_pixmap(dpi=dpi).save(png); print(png)
    print("PDF:", pdf, "| số trang:", len(doc))
