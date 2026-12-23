# -*- coding: utf-8 -*-
"""Học văn bản mẫu của Sở: đọc mọi .docx/.doc trong thư mục mẫu, tách các thành phần
(loại, số ký hiệu, trích yếu, kính gửi, nội dung, nơi nhận, người ký) và ghi chỉ mục
dùng làm ví dụ văn phong cho AI.

Dùng:  python hoc_mau.py [thu_muc_mau] [file_chi_muc]
Mặc định: <dữ liệu>\\mau  ->  <dữ liệu>\\kho-van-phong\\chi-muc.json
"""
import glob, json, os, re, sys
from docx import Document

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cau_hinh  # noqa: E402
MAU = cau_hinh.MAU
MAU_GD = cau_hinh.MAU_GD  # kết luận giám định (có dữ liệu cá nhân — chỉ dùng cục bộ)
CHI_MUC = cau_hinh.CHI_MUC

TEN_LOAI = {"QUYẾT ĐỊNH": "quyet_dinh", "TỜ TRÌNH": "to_trinh", "KẾ HOẠCH": "ke_hoach", "BÁO CÁO": "bao_cao",
            "THÔNG BÁO": "thong_bao", "GIẤY MỜI": "giay_moi", "HƯỚNG DẪN": "huong_dan", "BIÊN BẢN": "bien_ban",
            "CHƯƠNG TRÌNH": "chuong_trinh", "PHƯƠNG ÁN": "phuong_an", "ĐỀ ÁN": "de_an", "QUY CHẾ": "quy_che"}


def doc_sang_docx(path):
    """Chuyển .doc -> .docx bằng MS Word (nếu chưa có bản .docx)."""
    out = os.path.splitext(path)[0] + ".docx"
    if os.path.exists(out): return out
    import win32com.client
    w = win32com.client.DispatchEx("Word.Application"); w.Visible = False
    try:
        d = w.Documents.Open(os.path.abspath(path), ReadOnly=True); d.SaveAs2(os.path.abspath(out), FileFormat=16); d.Close(False)
    finally:
        w.Quit()
    return out


def tach(path):
    d = Document(path)
    o = {"file": os.path.basename(path), "loai": "cong_van", "so_ky_hieu": "", "trich_yeu": "",
         "kinh_gui": [], "noi_dung": [], "noi_nhan": [], "ky": []}
    cells = []
    for t in d.tables:
        for row in t.rows:
            for c in row.cells:
                txt = "\n".join(p.text.strip() for p in c.paragraphs if p.text.strip())
                if txt and txt not in cells: cells.append(txt)
    for txt in cells:
        lines = txt.split("\n")
        if lines[0].startswith("Số:"):
            o["so_ky_hieu"] = re.sub(r"\s+", " ", lines[0])
            vv = " ".join(l for l in lines[1:] if l)
            if vv: o["trich_yeu"] = re.sub(r"\s+", " ", vv)
        elif lines[0].startswith("Nơi nhận"):
            o["noi_nhan"] = [l.strip() for l in lines[1:]]
        elif re.match(r"(KT\.|TM\.|TL\.|Q\.|TUQ\.)?\s*(GIÁM ĐỐC|PHÓ GIÁM ĐỐC|CHÁNH)", lines[0]):
            o["ky"] = lines
        elif lines[0].startswith("Kính gửi"):
            o["kinh_gui"] = [re.sub(r"^Kính gửi:\s*", "", x).strip("- ;.") for x in lines if x.strip() != "Kính gửi:"]
    body = [p.text.strip() for p in d.paragraphs if p.text.strip()]
    if body and body[0].upper().startswith("KẾT LUẬN GIÁM ĐỊNH"):
        o["loai"] = "ket_luan_giam_dinh"
        tieu = []
        for x in body[1:4]:
            if not x.isupper(): break
            tieu.append(x)
        o["trich_yeu"] = " ".join(tieu)
        o["noi_dung"] = body[1 + len(tieu):]
        o["so_tu"] = sum(len(x.split()) for x in o["noi_dung"])
        return o
    if body and body[0].upper() in TEN_LOAI:
        o["loai"] = TEN_LOAI[body[0].upper()]
        ty = []
        for x in body[1:4]:
            if x.startswith(("Kính gửi", "Căn cứ")) or x.isupper(): break
            ty.append(x)
        o["trich_yeu"] = " ".join(ty)
    for x in body:
        if x.startswith("Kính gửi") and not o["kinh_gui"]:
            o["kinh_gui"] = [re.sub(r"^Kính gửi:\s*", "", x).strip()]
            continue
        if x.upper() in TEN_LOAI or x.startswith("Kính gửi"): continue
        o["noi_dung"].append(x)
    o["so_tu"] = sum(len(x.split()) for x in o["noi_dung"])
    return o


def hoc(mau_dir=None, chi_muc=CHI_MUC):
    os.makedirs(os.path.dirname(chi_muc), exist_ok=True)
    dirs = [mau_dir] if mau_dir else [MAU, MAU_GD]
    files = [f for d in dirs for f in sorted(glob.glob(os.path.join(d, "*.doc")))]
    for f in files:
        try: doc_sang_docx(f)
        except Exception as e: print("  bỏ qua", f, e)
    out = []
    for f in [f for d in dirs for f in sorted(glob.glob(os.path.join(d, "*.docx")))]:
        if os.path.basename(f).startswith("~$"): continue
        try:
            o = tach(f); out.append(o)
            print(f"  ✓ {o['file']}: {o['loai']}, {o['so_tu']} từ — {o['trich_yeu'][:70]}")
        except Exception as e:
            print(f"  ✗ {os.path.basename(f)}: {e}")
    with open(chi_muc, "w", encoding="utf-8") as fh:
        json.dump(out, fh, ensure_ascii=False, indent=1)
    return out


def chon_vi_du(loai, yeu_cau, so=2, chi_muc=CHI_MUC):
    """Chọn văn bản mẫu gần nhất: cùng loại trước, rồi trùng từ khóa nhiều nhất."""
    if not os.path.exists(chi_muc): hoc()
    with open(chi_muc, encoding="utf-8") as fh: ds = json.load(fh)
    tu = set(re.findall(r"\w{3,}", (yeu_cau or "").lower()))
    def diem(o):
        noi = (o["trich_yeu"] + " " + " ".join(o["noi_dung"])).lower()
        return (o["loai"] == loai) * 100 + len(tu & set(re.findall(r"\w{3,}", noi)))
    return sorted(ds, key=diem, reverse=True)[:so]


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]
    ds = hoc(*(a[:2]))
    print(f"Đã học {len(ds)} văn bản mẫu.")
