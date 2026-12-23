# -*- coding: utf-8 -*-
"""Tạo văn bản hành chính .docx đúng thể thức NĐ 30/2020/NĐ-CP theo mẫu Sở VHTTDL TP Cần Thơ.

Dùng:  python tao_van_ban.py <spec.json> <output.docx>
Xem SKILL.md để biết cấu trúc spec.
"""
import json, re, sys
from docx import Document
from docx.enum.section import WD_SECTION
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_LINE_SPACING
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Cm, Pt

FONT = "Times New Roman"
J, C, L, R = (WD_ALIGN_PARAGRAPH.JUSTIFY, WD_ALIGN_PARAGRAPH.CENTER,
              WD_ALIGN_PARAGRAPH.LEFT, WD_ALIGN_PARAGRAPH.RIGHT)

# ---- Mặc định của Sở (rút ra từ văn bản mẫu) ----
DEFAULT = {
    "co_quan_chu_quan": "UBND THÀNH PHỐ CẦN THƠ",
    "co_quan": ["SỞ VĂN HÓA, THỂ THAO", "VÀ DU LỊCH"],
    "dia_danh": "Cần Thơ",
    "viet_tat_co_quan": "SVHTTDL",
    "le": {"tren": 2.0, "duoi": 2.0, "trai": 3.0, "phai": 2.0},
    "co_chu": 14,
    "thut_dau_dong": 1.27,
    "cach_doan_truoc": 6,
    "cach_doan_sau": 0,
    "gian_dong": 1.0,
}

TEN_LOAI = {  # loai -> (tên loại in hoa, ký hiệu loại); None = công văn (không có tên loại)
    "cong_van": None,
    "quyet_dinh": ("QUYẾT ĐỊNH", "QĐ"),
    "to_trinh": ("TỜ TRÌNH", "TTr"),
    "ke_hoach": ("KẾ HOẠCH", "KH"),
    "bao_cao": ("BÁO CÁO", "BC"),
    "thong_bao": ("THÔNG BÁO", "TB"),
    "giay_moi": ("GIẤY MỜI", "GM"),
    "huong_dan": ("HƯỚNG DẪN", "HD"),
    "bien_ban": ("BIÊN BẢN", "BB"),
    "chuong_trinh": ("CHƯƠNG TRÌNH", "CTr"),
    "phuong_an": ("PHƯƠNG ÁN", "PA"),
    "de_an": ("ĐỀ ÁN", "ĐA"),
    "quy_che": ("QUY CHẾ", "QC"),
    "ket_luan_giam_dinh": ("KẾT LUẬN GIÁM ĐỊNH", ""),  # dựng riêng bằng build_ket_luan
    "ghi_nhan_giam_dinh": ("VĂN BẢN GHI NHẬN", ""),  # dựng riêng bằng build_ket_luan
}


# ---------------- tiện ích định dạng ----------------
def set_run_font(run, size=None, bold=None, italic=None, underline=None):
    run.font.name = FONT
    rpr = run._element.get_or_add_rPr()
    rfonts = rpr.find(qn("w:rFonts"))
    if rfonts is None:
        rfonts = OxmlElement("w:rFonts"); rpr.insert(0, rfonts)
    for a in ("w:ascii", "w:hAnsi", "w:eastAsia", "w:cs"):
        rfonts.set(qn(a), FONT)
    if size: run.font.size = Pt(size)
    if bold is not None: run.bold = bold
    if italic is not None: run.italic = italic
    if underline is not None: run.underline = underline
    return run


def fmt(p, align=None, before=0, after=0, indent=None, line=1.0, left=None, right=None,
        exact=None, keep_next=False):
    pf = p.paragraph_format
    if align is not None: p.alignment = align
    pf.space_before = Pt(before); pf.space_after = Pt(after)
    if exact:
        pf.line_spacing_rule = WD_LINE_SPACING.EXACTLY; pf.line_spacing = Pt(exact)
    else:
        pf.line_spacing = line
    if indent is not None: pf.first_line_indent = Cm(indent)
    if left is not None: pf.left_indent = Cm(left)
    if right is not None: pf.right_indent = Cm(right)
    if keep_next: pf.keep_with_next = True
    return p


INLINE = re.compile(r"(\*\*\*.+?\*\*\*|\*\*.+?\*\*|\*.+?\*)")


def add_rich(p, text, size, bold=False, italic=False):
    """Hỗ trợ **đậm**, *nghiêng*, ***đậm nghiêng*** trong chuỗi."""
    for part in INLINE.split(text):
        if not part: continue
        b, i = bold, italic
        if part.startswith("***") and part.endswith("***"): part, b, i = part[3:-3], True, True
        elif part.startswith("**") and part.endswith("**"): part, b = part[2:-2], True
        elif part.startswith("*") and part.endswith("*") and len(part) > 1: part, i = part[1:-1], True
        set_run_font(p.add_run(part), size, b, i)
    return p


def para(container, text="", size=14, bold=False, italic=False, **kw):
    p = container.add_paragraph()
    fmt(p, **kw)
    if text: add_rich(p, text, size, bold, italic)
    return p


def hline(container, width_cm, cell_width_cm, before=0, offset_cm=0.0):
    """Đường kẻ ngang mảnh, căn giữa: đoạn rỗng 1pt có viền dưới, thụt lề hai bên."""
    side = max((cell_width_cm - width_cm) / 2, 0)
    p = container.add_paragraph()
    fmt(p, before=before, exact=1, left=side + offset_cm, right=side - offset_cm)
    ppr = p._element.get_or_add_pPr()
    bdr = OxmlElement("w:pBdr"); b = OxmlElement("w:bottom")
    for k, v in (("w:val", "single"), ("w:sz", "6"), ("w:space", "1"), ("w:color", "000000")):
        b.set(qn(k), v)
    bdr.append(b); ppr.append(bdr)
    set_run_font(p.add_run(""), 1)
    return p


def no_borders(table):
    tblPr = table._element.tblPr
    borders = OxmlElement("w:tblBorders")
    for e in ("top", "left", "bottom", "right", "insideH", "insideV"):
        el = OxmlElement(f"w:{e}"); el.set(qn("w:val"), "nil"); borders.append(el)
    tblPr.append(borders)


def grid_borders(table):
    tblPr = table._element.tblPr
    borders = OxmlElement("w:tblBorders")
    for e in ("top", "left", "bottom", "right", "insideH", "insideV"):
        el = OxmlElement(f"w:{e}")
        for k, v in (("w:val", "single"), ("w:sz", "4"), ("w:space", "0"), ("w:color", "000000")):
            el.set(qn(k), v)
        borders.append(el)
    tblPr.append(borders)


def make_table(doc, widths, indent_cm=0.0):
    t = doc.add_table(rows=1, cols=len(widths))
    t.autofit = False
    t.alignment = WD_TABLE_ALIGNMENT.LEFT
    tblPr = t._element.tblPr
    lay = OxmlElement("w:tblLayout"); lay.set(qn("w:type"), "fixed"); tblPr.append(lay)
    if indent_cm:
        ind = OxmlElement("w:tblInd"); ind.set(qn("w:w"), str(int(indent_cm * 567))); ind.set(qn("w:type"), "dxa")
        tblPr.append(ind)
    no_borders(t)
    tw = OxmlElement("w:tblW"); tw.set(qn("w:w"), str(int(sum(widths) * 567))); tw.set(qn("w:type"), "dxa")
    old = tblPr.find(qn("w:tblW"))
    if old is not None: tblPr.remove(old)
    tblPr.append(tw)
    mar = OxmlElement("w:tblCellMar")  # lề ô nhỏ để quốc hiệu không xuống dòng
    for side in ("left", "right"):
        e = OxmlElement(f"w:{side}"); e.set(qn("w:w"), "57"); e.set(qn("w:type"), "dxa"); mar.append(e)
    tblPr.append(mar)
    grid = t._element.find(qn("w:tblGrid"))
    for gc, w in zip(grid.findall(qn("w:gridCol")), widths):
        gc.set(qn("w:w"), str(int(w * 567)))
    for i, w in enumerate(widths):
        t.columns[i].width = Cm(w)
        for cell in t.columns[i].cells: cell.width = Cm(w)
    return t


def cell_clear(cell):
    """Trả về cell, xóa đoạn rỗng mặc định để thêm đoạn mới."""
    for p in list(cell.paragraphs):
        p._element.getparent().remove(p._element)
    return cell


def add_page_number(section, size=13):
    section.different_first_page_header_footer = True  # trang 1 không đánh số
    hdr = section.header
    p = hdr.paragraphs[0] if hdr.paragraphs else hdr.add_paragraph()
    fmt(p, align=C)
    r = set_run_font(p.add_run(), size)
    for tag, attr in (("w:fldChar", "begin"), ("w:instrText", " PAGE "), ("w:fldChar", "end")):
        el = OxmlElement(tag)
        if tag == "w:fldChar": el.set(qn("w:fldCharType"), attr)
        else: el.set(qn("xml:space"), "preserve"); el.text = attr
        r._element.append(el)


# ---------------- các thành phần thể thức ----------------
def so_ky_hieu(spec, ten_loai):
    if spec.get("so_ky_hieu"):
        skh = spec["so_ky_hieu"]
    else:
        vt = spec.get("viet_tat_co_quan", DEFAULT["viet_tat_co_quan"])
        don_vi = spec.get("don_vi_soan", "")
        if ten_loai:  # QĐ-SVHTTDL, TTr-SVHTTDL ...
            skh = f"{ten_loai[1]}-{vt}" + (f"-{don_vi}" if spec.get("ky_hieu_kem_don_vi") and don_vi else "")
        else:          # công văn: SVHTTDL-TTBCXB
            skh = vt + (f"-{don_vi}" if don_vi else "")
    so = spec.get("so", "")
    return f"Số: {so}/{skh}" if so else f"Số:          /{skh}"


def ngay_thang(spec):
    dd = spec.get("dia_danh", DEFAULT["dia_danh"])
    n = spec.get("ngay")  # "dd/mm/yyyy" hoặc dict hoặc None
    if isinstance(n, str) and re.match(r"\d{1,2}/\d{1,2}/\d{4}", n):
        d, m, y = [int(x) for x in n.split("/")]
        d_s = f"{d:02d}" if d < 10 else str(d)          # ngày < 10 thêm 0
        m_s = f"{m:02d}" if m < 3 else str(m)           # tháng 1, 2 thêm 0
        return f"{dd}, ngày {d_s} tháng {m_s} năm {y}"
    nam = spec.get("nam", 2026)
    thang = spec.get("thang")  # ghi sẵn tháng, để trống ngày
    if thang:
        t = int(thang); t_s = f"{t:02d}" if t < 3 else str(t)
        return f"{dd}, ngày      tháng {t_s} năm {nam}"
    return f"{dd}, ngày      tháng      năm {nam}"


def header_block(doc, spec, ten_loai, cw):
    LW = spec.get("_lw", 6.5); RW = cw - LW + 0.6   # bảng tràn ra ngoài lề ~0,3 cm mỗi bên như mẫu của Sở
    t = make_table(doc, [LW, RW], indent_cm=-0.3)
    t.add_row()
    l0, r0 = cell_clear(t.cell(0, 0)), cell_clear(t.cell(0, 1))
    l1, r1 = cell_clear(t.cell(1, 0)), cell_clear(t.cell(1, 1))
    # Ô 1: cơ quan chủ quản + cơ quan ban hành
    cq = spec.get("co_quan_chu_quan", DEFAULT["co_quan_chu_quan"])
    if cq: para(l0, cq, 13, align=C)
    for line in spec.get("co_quan", DEFAULT["co_quan"]):
        para(l0, line, 13, bold=True, align=C)
    hline(l0, spec.get("_do_dai_gach_cq", 2.3), LW, before=1)
    # Ô 2: quốc hiệu, tiêu ngữ
    para(r0, "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM", 13, bold=True, align=C)
    para(r0, "Độc lập - Tự do - Hạnh phúc", 14, bold=True, align=C)
    hline(r0, 6.0, RW, before=1)
    # Hàng 2: số, ký hiệu (+ V/v nếu công văn) | địa danh, ngày tháng
    para(l1, so_ky_hieu(spec, ten_loai), 13, align=C, before=6)
    if not ten_loai and spec.get("trich_yeu"):
        ty = spec["trich_yeu"]
        if not ty.lower().startswith("v/v"): ty = "V/v " + ty
        para(l1, ty, 13, align=C, before=3)
    para(r1, ngay_thang(spec), 14, italic=True, align=C, before=6)


def ten_loai_block(doc, spec, ten_loai, cw):
    para(doc, ten_loai[0], 14, bold=True, align=C, before=spec.get("_cach_ten_loai", 18), keep_next=True)
    for line in spec.get("trich_yeu", "").split("\n"):
        if line.strip(): para(doc, line.strip(), 14, bold=True, align=C, keep_next=True)
    hline(doc, 3.0, cw, before=2)


def kinh_gui_block(doc, ds, cw, tren=18, duoi=18):
    """Kính gửi: mặc định cách trên 18pt, dưới 18pt (đổi bằng cau_hinh.cach_kinh_gui = [trên, dưới])."""
    if not ds: return
    if isinstance(ds, str): ds = [ds]
    if len(ds) == 1:
        para(doc, f"Kính gửi: {ds[0]}", 14, align=C, before=tren, after=duoi)
        return
    t = make_table(doc, [5.0, cw - 5.0])
    a, b = cell_clear(t.cell(0, 0)), cell_clear(t.cell(0, 1))
    para(a, "Kính gửi:", 14, align=R, before=tren)
    for i, x in enumerate(ds):
        end = "." if i == len(ds) - 1 else ";"
        x = x.rstrip(";.")
        para(b, f"- {x}{end}", 14, align=L, before=tren if i == 0 else 0, after=duoi if i == len(ds) - 1 else 0)


def body_block(doc, blocks, cfg, cw, loai):
    sz = cfg["co_chu"]; ind = cfg["thut_dau_dong"]
    base = dict(align=J, before=cfg["cach_doan_truoc"], after=cfg["cach_doan_sau"],
                indent=ind, line=cfg["gian_dong"])
    for b in blocks:
        if isinstance(b, dict):
            if "bang" in b: table_block(doc, b, cw); continue
            if "can_cu" in b:  # dùng trong QĐ
                for x in b["can_cu"]: para(doc, x, sz, italic=True, **base)
                continue
            raise ValueError(f"Khối không hỗ trợ: {b}")
        s = b.rstrip()
        if s == "":
            continue
        if s.startswith("### "):                      # tiêu đề cấp 3: đậm nghiêng
            para(doc, s[4:], sz, bold=True, italic=True, keep_next=True, **base)
        elif s.startswith("## "):                     # tiêu đề cấp 2 (1., 2., a)...): đậm
            para(doc, s[3:], sz, bold=True, keep_next=True, **base)
        elif s.startswith("# "):                      # tiêu đề lớn (I., II., Chương): đậm, căn giữa nếu là Chương
            txt = s[2:]
            al = C if re.match(r"(Chương|Mục|PHẦN|Phần)\b", txt) else J
            para(doc, txt, sz, bold=True, keep_next=True, **{**base, "align": al, "indent": 0 if al == C else ind})
        elif s.startswith("> "):                      # dòng căn giữa nghiêng (đính kèm...)
            para(doc, s[2:], sz, italic=True, **{**base, "align": C, "indent": 0})
        elif s.startswith("!! "):                     # kết luận nhấn mạnh: đậm, gạch chân
            p = para(doc, "", sz, **base); r = set_run_font(p.add_run(s[3:]), sz, True); r.underline = True
        elif s.startswith("^ "):                      # dòng căn giữa đậm
            para(doc, s[2:], sz, bold=True, keep_next=True, **{**base, "align": C, "indent": 0})
        elif loai == "quyet_dinh" and re.match(r"Điều \d+\.", s):
            m = re.match(r"(Điều \d+\.)(.*)", s)
            p = para(doc, "", sz, **base)
            set_run_font(p.add_run(m.group(1)), sz, True)
            add_rich(p, m.group(2), sz)
        else:
            para(doc, s, sz, **base)


def table_block(doc, b, cw):
    rows = b["bang"]; ncol = max(len(r) for r in rows)
    widths = b.get("do_rong") or [cw / ncol] * ncol
    if b.get("tieu_de"):
        para(doc, b["tieu_de"], 14, bold=True, align=C, before=6, after=6)
    else:
        para(doc, "", 6)
    t = doc.add_table(rows=len(rows), cols=ncol)
    t.alignment = WD_TABLE_ALIGNMENT.CENTER
    grid_borders(t)
    sz = b.get("co_chu", 13)
    for i, r in enumerate(rows):
        for j in range(ncol):
            c = cell_clear(t.cell(i, j)); c.width = Cm(widths[j])
            txt = str(r[j]) if j < len(r) else ""
            hdr = i == 0 and b.get("dong_tieu_de", True)
            al = C if hdr or j == 0 and re.fullmatch(r"\d+\.?", txt) else J
            para(c, txt, sz, bold=hdr, align=al, before=3, after=3)
    para(doc, "", 6)


def sign_block(doc, spec, cw):
    nn = spec.get("noi_nhan", ["Như trên;", f"Lưu: VT, {spec.get('don_vi_soan', '')}."])
    ky = spec.get("ky", {})
    lw = cw / 2 - 0.4
    t = make_table(doc, [lw, cw - lw])
    a, b = cell_clear(t.cell(0, 0)), cell_clear(t.cell(0, 1))
    para(a, "Nơi nhận:", 12, bold=True, italic=True, before=12)
    for i, x in enumerate(nn):
        x = x.lstrip("- ").rstrip()
        if i < len(nn) - 1 and not x.endswith((";", ":")): x += ";"
        if i == len(nn) - 1 and not x.endswith("."): x = x.rstrip(";") + "."
        para(a, f"- {x}", 11, align=L)
    first = True
    for line in (ky.get("quyen_han"), ky.get("chuc_vu")):
        if line:
            para(b, line.upper(), 14, bold=True, align=C, before=12 if first else 0); first = False
    for _ in range(ky.get("dong_trong", 4)):
        para(b, "", 14, align=C)
    if ky.get("ho_ten"):
        para(b, ky["ho_ten"], 14, bold=True, align=C)
    # Không để khối chữ ký bị tách trang; kéo đoạn nội dung cuối đi cùng
    trPr = t.rows[0]._tr.get_or_add_trPr()
    cs = OxmlElement("w:cantSplit"); trPr.append(cs)
    for c in (a, b):
        for p in c.paragraphs: p.paragraph_format.keep_with_next = True
    body = [p for p in doc.paragraphs if p.text.strip()]
    if body: body[-1].paragraph_format.keep_with_next = True


# ---------------- kết luận giám định tư pháp (giám định tập thể) ----------------
KL_MUC = ["1. Người giám định tư pháp:", "2. Người trưng cầu giám định:",
          "3. Thông tin xác định đối tượng giám định:", "4. Thời gian tiếp nhận văn bản trưng cầu giám định:",
          "5. Nội dung yêu cầu giám định:", "6. Phương pháp thực hiện giám định:",
          "7. Kết luận về đối tượng giám định:", "8. Thời gian, địa điểm hoàn thành việc giám định:"]


def build_ket_luan(spec, out):
    """Kết luận giám định tập thể theo mẫu Sở đang dùng (TT 04/2026/TT-BVHTTDL).
    Dùng chung cho văn bản ghi nhận quá trình giám định (loai = ghi_nhan_giam_dinh)."""
    if spec.get("loai") == "ghi_nhan_giam_dinh":
        spec = {"ten_van_ban": "VĂN BẢN GHI NHẬN",
                "tieu_de_phu": ["QUÁ TRÌNH THỰC HIỆN GIÁM ĐỊNH TƯ PHÁP"],
                "tieu_de_ky": "CÁC GIÁM ĐỊNH VIÊN", "xac_nhan_so": False, **spec}
    cfg = {**DEFAULT, **spec.get("cau_hinh", {})}
    doc = Document()
    st = doc.styles["Normal"]; st.font.name = FONT; st.font.size = Pt(14)
    st.element.rPr.rFonts.set(qn("w:eastAsia"), FONT); st.paragraph_format.space_after = Pt(0)
    s = doc.sections[0]
    s.page_width, s.page_height = Cm(21.0), Cm(29.7)
    le = cfg["le"]
    s.top_margin, s.bottom_margin = Cm(le["tren"]), Cm(le["duoi"])
    s.left_margin, s.right_margin = Cm(le["trai"]), Cm(le["phai"])
    s.header_distance = Cm(1.25)
    cw = 21.0 - le["trai"] - le["phai"]
    add_page_number(s)

    # Phần đầu: cơ quan + "GIÁM ĐỊNH TẬP THỂ" | quốc hiệu, tiêu ngữ (không có số, ngày)
    LW = 8.6; RW = 9.9   # bản gốc rộng ~19 cm, tràn ra ngoài lề trái ~1,2 cm
    t = make_table(doc, [LW, RW], indent_cm=-1.2)
    l0, r0 = cell_clear(t.cell(0, 0)), cell_clear(t.cell(0, 1))
    for x in spec.get("co_quan_kl", ["SỞ VĂN HÓA, THỂ THAO VÀ DU LỊCH", "THÀNH PHỐ CẦN THƠ"]):
        para(l0, x, 13, align=C)
    para(l0, spec.get("hinh_thuc_giam_dinh", "GIÁM ĐỊNH TẬP THỂ"), 13, bold=True, align=C)
    para(r0, "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM", 13, bold=True, align=C)
    para(r0, "Độc lập - Tự do - Hạnh phúc", 13, bold=True, align=C)
    hline(r0, 5.6, RW, before=1)

    # Tên văn bản
    para(doc, spec.get("ten_van_ban", "KẾT LUẬN GIÁM ĐỊNH"), 14, bold=True, align=C, before=24, keep_next=True)
    tieu = spec.get("tieu_de_phu") or [
        "CÁC NỘI DUNG THEO QUYẾT ĐỊNH TRƯNG CẦU GIÁM ĐỊNH",
        f"SỐ {spec.get('so_qd_trung_cau', '…').upper()}"]
    if isinstance(tieu, str): tieu = tieu.split("\n")
    for i, x in enumerate(tieu):
        para(doc, x.upper(), 14, bold=True, align=C, after=10 if i == len(tieu) - 1 else 0, keep_next=True)

    # Nội dung: cùng cú pháp với văn bản thường; "## " = mục đậm (1., 7.1.), "!! " = kết luận in đậm gạch chân
    base = dict(align=J, before=3, after=3, indent=1.0, line=cfg.get("gian_dong_kl", 1.25))
    for b in spec.get("noi_dung", []):
        if isinstance(b, dict) and "bang" in b:
            table_block(doc, b, cw); continue
        x = str(b).rstrip()
        if not x: continue
        if x.startswith("## ") or x.startswith("# "):
            para(doc, x.split(" ", 1)[1], 14, bold=True, keep_next=True, **base)
        elif x.startswith("### "):
            para(doc, x[4:], 14, bold=True, italic=True, keep_next=True, **base)
        elif x.startswith("!! "):
            p = para(doc, "", 14, **base); r = set_run_font(p.add_run(x[3:]), 14, True); r.underline = True
        elif x.startswith("> "):
            para(doc, x[2:], 14, italic=True, **base)
        elif x.startswith("- "):
            para(doc, x, 14, **{**base, "before": 1.5, "after": 1.5})
        else:
            para(doc, x, 14, **base)
    # Đoạn chốt cuối đi cùng khối chữ ký, tránh chữ ký nằm một mình ở trang mới
    body = [p for p in doc.paragraphs if p.text.strip()]
    if body: body[-1].paragraph_format.keep_with_next = True

    # Chữ ký các thành viên
    para(doc, spec.get("tieu_de_ky", "CHỮ KÝ CÁC THÀNH VIÊN GIÁM ĐỊNH TẬP THỂ"), 14, bold=True, align=C,
         before=10, keep_next=True)
    para(doc, "(Ký và ghi rõ họ, tên)", 14, italic=True, align=C, keep_next=True)
    tv = spec.get("thanh_vien", [])
    for k in range(0, len(tv), 2):
        hang = tv[k:k + 2]
        tt = make_table(doc, [cw / 2, cw / 2])
        for j, ten in enumerate(hang):
            c = cell_clear(tt.cell(0, j))
            para(c, ten, 14, bold=True, align=C, before=70 if k == 0 else 50)
        if len(hang) == 1:
            cell_clear(tt.cell(0, 1)); para(tt.cell(0, 1), "", 14)
        tt.rows[0]._tr.get_or_add_trPr().append(OxmlElement("w:cantSplit"))

    # Người giúp việc cho người giám định (nếu có)
    gv = spec.get("nguoi_giup_viec")
    if gv:
        # giữ hàng chữ ký giám định viên đi cùng khối người giúp việc
        for c in tt.rows[0].cells:
            for p in c.paragraphs: p.paragraph_format.keep_with_next = True
        para(doc, gv.get("chuc_danh", "NGƯỜI GIÚP VIỆC CHO NGƯỜI GIÁM ĐỊNH TƯ PHÁP"), 14, bold=True, align=C,
             before=12, keep_next=True)
        para(doc, "(Ký và ghi rõ họ, tên)", 14, italic=True, align=C, keep_next=True)
        para(doc, gv.get("ho_ten", ""), 14, bold=True, align=C, before=70)
    if spec.get("xac_nhan_so", True) is False:
        doc.core_properties.title = spec.get("ten_van_ban", "") + " " + spec.get("so_qd_trung_cau", "")
        doc.save(out)
        return out

    # Xác nhận của Sở
    xn_tieu = spec.get("tieu_de_xac_nhan", ["XÁC NHẬN CỦA SỞ VĂN HÓA, THỂ THAO VÀ DU LỊCH", "THÀNH PHỐ CẦN THƠ"])
    for i, x in enumerate(xn_tieu):
        para(doc, x, 14, bold=True, align=C, before=18 if i == 0 else 0, after=6 if i == len(xn_tieu) - 1 else 0,
             keep_next=True)
    if spec.get("xac_nhan"):
        para(doc, spec["xac_nhan"], 14, align=J, before=3, after=3, line=1.25, keep_next=True)
    ky = spec.get("ky", {})
    tk = make_table(doc, [cw / 2 - 1, cw / 2 + 1])
    b = cell_clear(tk.cell(0, 1)); cell_clear(tk.cell(0, 0)); para(tk.cell(0, 0), "", 14)
    para(b, ngay_thang(spec), 14, italic=True, align=C, before=8)
    for line in (ky.get("quyen_han"), ky.get("chuc_vu")):
        if line: para(b, line.upper(), 14, bold=True, align=C)
    for _ in range(ky.get("dong_trong", 4)): para(b, "", 14, align=C)
    if ky.get("ho_ten"): para(b, ky["ho_ten"], 14, bold=True, align=C)
    tk.rows[0]._tr.get_or_add_trPr().append(OxmlElement("w:cantSplit"))
    doc.core_properties.title = "Kết luận giám định " + spec.get("so_qd_trung_cau", "")
    doc.save(out)
    return out


# ---------------- dựng văn bản ----------------
def build(spec, out):
    try:  # tên cơ quan, địa danh, ký hiệu… lấy từ cấu hình cơ quan (spec ghi rõ thì spec thắng)
        import cau_hinh
        spec = {**cau_hinh.cho_van_ban(), **spec}
    except ImportError:
        pass
    if spec.get("loai") in ("ket_luan_giam_dinh", "ghi_nhan_giam_dinh"):
        return build_ket_luan(spec, out)
    cfg = {**DEFAULT, **spec.get("cau_hinh", {})}
    loai = spec.get("loai", "cong_van")
    if loai not in TEN_LOAI: raise ValueError(f"loai không hợp lệ: {loai}. Chọn: {list(TEN_LOAI)}")
    ten_loai = TEN_LOAI[loai]
    if spec.get("ten_loai"):  # loại khác do người dùng nêu
        ten_loai = (spec["ten_loai"].upper(), spec.get("ky_hieu_loai", ""))

    doc = Document()
    st = doc.styles["Normal"]; st.font.name = FONT; st.font.size = Pt(cfg["co_chu"])
    st.element.rPr.rFonts.set(qn("w:eastAsia"), FONT)
    st.paragraph_format.space_after = Pt(0)
    doc.core_properties.language = "vi-VN"
    doc.core_properties.title = spec.get("trich_yeu", "")[:200]

    s = doc.sections[0]
    s.page_width, s.page_height = Cm(21.0), Cm(29.7)
    le = cfg["le"]
    s.top_margin, s.bottom_margin = Cm(le["tren"]), Cm(le["duoi"])
    s.left_margin, s.right_margin = Cm(le["trai"]), Cm(le["phai"])
    s.header_distance = Cm(1.0); s.footer_distance = Cm(1.0)
    cw = 21.0 - le["trai"] - le["phai"]
    add_page_number(s)

    # python-docx tạo sẵn 1 đoạn rỗng? -> không; bắt đầu bằng bảng tiêu đề
    header_block(doc, spec, ten_loai, cw)
    if ten_loai:
        ten_loai_block(doc, spec, ten_loai, cw)
    if loai == "quyet_dinh":
        tq = spec.get("tham_quyen", ["GIÁM ĐỐC SỞ VĂN HÓA, THỂ THAO VÀ DU LỊCH", "THÀNH PHỐ CẦN THƠ"])
        for i, x in enumerate(tq):
            para(doc, x.upper(), 14, bold=True, align=C, before=12 if i == 0 else 0, after=6 if i == len(tq) - 1 else 0)
        base = dict(align=J, before=cfg["cach_doan_truoc"], after=cfg["cach_doan_sau"],
                    indent=cfg["thut_dau_dong"], line=cfg["gian_dong"])
        cc = spec.get("can_cu", [])
        for i, x in enumerate(cc):
            x = x.rstrip(" ;.")
            para(doc, x + (";" if i < len(cc) - 1 else "."), cfg["co_chu"], italic=True, **base)
        para(doc, "QUYẾT ĐỊNH:", 14, bold=True, align=C, before=12, after=6)
    else:
        kinh_gui_block(doc, spec.get("kinh_gui"), cw, *spec.get("cach_kinh_gui", [18, 18]))
        if spec.get("can_cu"):
            base = dict(align=J, before=cfg["cach_doan_truoc"], after=cfg["cach_doan_sau"],
                        indent=cfg["thut_dau_dong"], line=cfg["gian_dong"])
            for x in spec["can_cu"]: para(doc, x, cfg["co_chu"], **base)
    body_block(doc, spec.get("noi_dung", []), cfg, cw, loai)
    if spec.get("ket"):
        para(doc, spec["ket"], cfg["co_chu"], align=J, before=cfg["cach_doan_truoc"], indent=cfg["thut_dau_dong"])
    sign_block(doc, spec, cw)
    doc.save(out)
    return out


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) < 3:
        print(__doc__); sys.exit(1)
    with open(sys.argv[1], encoding="utf-8") as f:
        spec = json.load(f)
    print("Đã tạo:", build(spec, sys.argv[2]))
