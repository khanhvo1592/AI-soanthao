# -*- coding: utf-8 -*-
"""Rà soát thể thức một file .docx theo NĐ 30/2020/NĐ-CP (phần kiểm tra được bằng máy).

Dùng:  python kiem_tra.py <file.docx>
In ra danh sách LỖI / CẢNH BÁO / ĐẠT. Không sửa file.
"""
import re, sys
from docx import Document
from docx.enum.text import WD_ALIGN_PARAGRAPH

CM = 360000


def text_all(doc):
    out = []
    for t in doc.tables:
        for row in t.rows:
            for c in row.cells:
                out += [p for p in c.paragraphs]
    return out + list(doc.paragraphs)


def run_size(p, doc):
    for r in p.runs:
        if r.text.strip():
            if r.font.size: return r.font.size.pt
    if p.style.font.size: return p.style.font.size.pt
    n = doc.styles["Normal"].font.size
    return n.pt if n else None


def main(path):
    doc = Document(path)
    loi, cb, ok = [], [], []
    s = doc.sections[0]
    w, h = round(s.page_width / CM, 1), round(s.page_height / CM, 1)
    (ok if (w, h) == (21.0, 29.7) else loi).append(f"Khổ giấy {w}x{h} cm (yêu cầu A4 21x29,7)")
    m = {k: round(getattr(s, k + "_margin") / CM, 2) for k in ("top", "bottom", "left", "right")}
    rng = {"top": (2, 2.5), "bottom": (2, 2.5), "left": (3, 3.5), "right": (1.5, 2)}
    ten = {"top": "trên", "bottom": "dưới", "left": "trái", "right": "phải"}
    for k, (a, b) in rng.items():
        (ok if a <= m[k] <= b else loi).append(f"Lề {ten[k]} {m[k]} cm (quy định {a}-{b} cm)")

    paras = text_all(doc)
    full = "\n".join(p.text for p in paras)
    fonts = set()
    for p in paras:
        for r in p.runs:
            if r.text.strip() and r.font.name: fonts.add(r.font.name)
    nf = doc.styles["Normal"].font.name
    if nf: fonts.add(nf)
    bad = {f for f in fonts if "Times New Roman" not in f}
    (loi if bad else ok).append(f"Phông chữ: {', '.join(sorted(fonts)) or 'mặc định'}" + (" — phải dùng Times New Roman (Unicode TCVN 6909)" if bad else ""))

    la_kl = "KẾT LUẬN GIÁM ĐỊNH" in full
    la_gn = "VĂN BẢN GHI NHẬN" in full and "GIÁM ĐỊNH" in full  # ghi nhận quá trình giám định
    la_gd = la_kl or la_gn
    # Quốc hiệu, tiêu ngữ
    (ok if "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM" in full else loi).append("Quốc hiệu 'CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM'")
    if re.search(r"Độc lập\s*-\s*Tự do\s*-\s*Hạnh phúc", full): ok.append("Tiêu ngữ")
    elif re.search(r"Độc lập\s*[–—]\s*Tự do", full): loi.append("Tiêu ngữ dùng gạch dài '–' — NĐ 30 dùng gạch nối '-' có cách chữ")
    else: loi.append("Thiếu tiêu ngữ 'Độc lập - Tự do - Hạnh phúc'")
    # Kết luận giám định: kiểm tra 8 mục bắt buộc thay cho số/ký hiệu, nơi nhận
    if la_kl:
        muc = ["Người giám định tư pháp", "Người trưng cầu giám định", "Thông tin xác định đối tượng giám định",
               "Thời gian tiếp nhận văn bản trưng cầu", "Nội dung yêu cầu giám định", "Phương pháp thực hiện giám định",
               "Kết luận về đối tượng giám định", "Thời gian, địa điểm hoàn thành"]
        for i, x in enumerate(muc, 1):
            (ok if re.search(rf"{i}\.\s*{re.escape(x)}", full) else loi).append(f"Mục {i}. {x}")
        tq = re.search(r"SỐ\s+([\w./-]+)", full)
        vb = re.search(r"Văn bản trưng cầu giám định số:\s*([\w./-]+)", full)
        if tq and vb and tq.group(1).rstrip(".") != vb.group(1).rstrip("."):
            loi.append(f"Số QĐ trưng cầu ở tên văn bản ({tq.group(1)}) khác mục 2c ({vb.group(1)})")
        if "CHỮ KÝ CÁC THÀNH VIÊN" not in full: loi.append("Thiếu phần chữ ký các thành viên giám định")
        if "XÁC NHẬN CỦA SỞ" not in full: cb.append("Thiếu phần xác nhận của Sở")
        n = re.findall(r"^(\d+)\) ", full, re.M)
        if n and [int(x) for x in n] != list(range(1, len(n) + 1)):
            cb.append(f"Đánh số liệt kê 1), 2)… bị nhảy: {', '.join(n)}")
    if la_gn:
        for i, x in enumerate(["Tình trạng tài liệu", "Thời gian, địa điểm thực hiện giám định",
                               "Nội dung, diễn biến quá trình", "Những vấn đề phát sinh"], 1):
            (ok if re.search(rf"{i}\.\s*{re.escape(x)}", full) else loi).append(f"Mục {i}. {x}")
        if "CÁC GIÁM ĐỊNH VIÊN" not in full: loi.append("Thiếu phần chữ ký các giám định viên")
    mm = None if la_gd else re.search(r"Số:\s*([^\n]*)", full)
    if la_gd:
        pass
    elif mm:
        skh = mm.group(1).strip()
        ok.append(f"Số, ký hiệu: '{skh}'")
        if re.search(r"/\s+\S|\S\s+-|-\s+\S", skh.split("/", 1)[-1]):
            cb.append(f"Ký hiệu có khoảng trắng thừa: '{skh}'")
    else: loi.append("Thiếu 'Số:' ký hiệu văn bản")
    # Địa danh, ngày tháng
    d = re.search(r"[^\n,]+, ngày[^\n]*năm\s*\d{4}", full)
    if not d and re.search(r"[^\n,]+, ngày[^\n]*tháng[^\n]*năm", full):
        cb.append("Dòng địa danh, ngày tháng chưa ghi năm (nên ghi sẵn năm, để trống ngày/tháng cho văn thư)")
        d = re.search(r"[^\n,]+, ngày[^\n]*năm", full)
    if la_gn:
        pass
    elif d:
        ok.append(f"Địa danh, ngày tháng: '{d.group(0).strip()}'")
        dd = re.search(r"ngày (\d+) tháng (\d+)", d.group(0))
        if dd:
            if int(dd.group(1)) < 10 and not dd.group(1).startswith("0"): loi.append("Ngày < 10 phải ghi thêm số 0 phía trước")
            if int(dd.group(2)) < 3 and not dd.group(2).startswith("0"): loi.append("Tháng 1, 2 phải ghi thêm số 0 phía trước")
    else: loi.append("Thiếu địa danh, ngày tháng năm")
    for p in ([] if la_gn else paras):
        if ", ngày" in p.text and "năm" in p.text:
            if not any(r.italic for r in p.runs if r.text.strip()): cb.append("Dòng địa danh, ngày tháng nên in nghiêng")
            break
    # Nơi nhận
    nn = [p for p in paras if p.text.strip().startswith("Nơi nhận")]
    if la_gd:
        pass
    elif nn:
        p = nn[0]; r = [x for x in p.runs if x.text.strip()]
        if r and not (r[0].bold and r[0].italic): cb.append("'Nơi nhận:' phải in đậm nghiêng, cỡ 12")
        sz = run_size(p, doc)
        if sz and sz != 12: cb.append(f"'Nơi nhận:' cỡ {sz} (quy định 12)")
        ok.append("Có 'Nơi nhận'")
    else: loi.append("Thiếu 'Nơi nhận'")
    if not la_gd and not re.search(r"Lưu:\s*VT", full): cb.append("Nơi nhận nên có '- Lưu: VT, <đơn vị soạn thảo>.'")
    # Trích yếu công văn
    if re.search(r"V/v", full): ok.append("Có trích yếu 'V/v' (công văn)")
    # Quyền hạn ký
    if re.search(r"\b(KT|TM|Q|TL|TUQ)\.\s", full) or re.search(r"\nGIÁM ĐỐC\n", full): ok.append("Có quyền hạn, chức vụ người ký")
    elif not la_gn: cb.append("Không thấy quyền hạn, chức vụ người ký (KT./TM./GIÁM ĐỐC...)")

    # Cỡ chữ & căn đều phần nội dung chính
    body = [p for p in doc.paragraphs if len(p.text.strip()) > 60]
    if body:
        sizes = {run_size(p, doc) for p in body}
        sizes.discard(None)
        if sizes and not all(13 <= x <= 14 for x in sizes): loi.append(f"Cỡ chữ nội dung {sorted(sizes)} (quy định 13-14)")
        else: ok.append(f"Cỡ chữ nội dung {sorted(sizes) or 'mặc định'}")
        nj = [p for p in body if p.alignment not in (WD_ALIGN_PARAGRAPH.JUSTIFY, None, WD_ALIGN_PARAGRAPH.CENTER)]
        nj2 = [p for p in body if p.alignment is None]
        if nj: cb.append(f"{len(nj)} đoạn nội dung không căn đều hai bên")
        if nj2: cb.append(f"{len(nj2)} đoạn nội dung căn mặc định (trái) — nên căn đều hai bên")
        ind = [p for p in body if p.paragraph_format.first_line_indent is not None
               and p.alignment != WD_ALIGN_PARAGRAPH.CENTER]
        vals = sorted({round(p.paragraph_format.first_line_indent / CM, 2) for p in ind})
        badind = [v for v in vals if not (0.95 <= v <= 1.27)]
        if badind: cb.append(f"Thụt đầu dòng {badind} cm (quy định 1-1,27 cm)")
        if len(ind) < len(body) / 2: cb.append("Nhiều đoạn nội dung không thụt đầu dòng")
        ls = {p.paragraph_format.line_spacing for p in body if isinstance(p.paragraph_format.line_spacing, float)}
        if any(x > 1.5 for x in ls): loi.append(f"Giãn dòng {sorted(ls)} vượt 1,5 lines")
    # Số trang
    s0 = doc.sections[0]
    has_page = any("PAGE" in el.text for hdr in [s0.header] for el in hdr._element.iter() if el.tag.endswith("instrText") and el.text)
    if has_page:
        ok.append("Có đánh số trang ở header")
        if not s0.different_first_page_header_footer: cb.append("Trang 1 không được đánh số — bật 'Different first page'")
    else:
        cb.append("Chưa đánh số trang (bắt buộc nếu văn bản > 1 trang; giữa, trên đầu trang, cỡ 13-14)")
    # Kết thúc
    if re.search(r"\./\.", full): ok.append("Có dấu kết thúc './.'")
    else: cb.append("Không thấy dấu kết thúc './.' ở cuối nội dung (hoặc 'Trân trọng./.')")
    if "Uỷ" in full or "Hoá" in full: cb.append("Dùng kiểu bỏ dấu cũ ('Uỷ', 'Hoá') lẫn kiểu mới ('Ủy', 'Hóa') — nên thống nhất")
    if re.search(r" [,;.:]", full): cb.append("Có khoảng trắng trước dấu câu")
    if "  " in "\n".join(p.text for p in doc.paragraphs): cb.append("Có hai khoảng trắng liên tiếp trong nội dung")

    print(f"=== KẾT QUẢ RÀ SOÁT: {path}")
    for t, lst in (("LỖI", loi), ("CẢNH BÁO", cb), ("ĐẠT", ok)):
        for x in lst: print(f"[{t}] {x}")
    print(f"--- {len(loi)} lỗi, {len(cb)} cảnh báo")
    return len(loi)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(1 if main(sys.argv[1]) else 0)
