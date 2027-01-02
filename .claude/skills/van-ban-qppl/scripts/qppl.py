"""Kho văn bản quy phạm pháp luật: nạp, liệt kê, tra cứu.

  python qppl.py nap <file.docx> --so 174/2026/NĐ-CP --ngay 15/05/2026 --hieu-luc 01/07/2026
                     --co-quan "Chính phủ" --trich-yeu "Quy định ..." [--loai "Nghị định"] [--ghi-de]
  python qppl.py ds
  python qppl.py tra 174/2026 --dieu 95            # nguyên văn một điều (nhiều điều: 95,104 hoặc 92-97)
  python qppl.py tra 174/2026 --muc-luc
  python qppl.py tra 174/2026 --tim "mạng xã hội"  # mỗi dòng khớp kèm số điều; bỏ số văn bản để tìm cả kho
"""
import argparse
import json
import re
import sys
import unicodedata
from pathlib import Path

KHO = Path(__file__).resolve().parent.parent / "kho"
DANH_MUC = KHO / "danh-muc.json"


def chuan(s):
    return re.sub(r"\s+", " ", unicodedata.normalize("NFC", s).replace("\xa0", " ")).strip()


def doc_danh_muc():
    return json.loads(DANH_MUC.read_text(encoding="utf-8")) if DANH_MUC.exists() else []


def ten_tep(so):
    s = unicodedata.normalize("NFD", so.lower().replace("đ", "d"))
    s = s.encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", s).strip("-") + ".md"


def doc_docx(tep):
    """Trả về các dòng markdown: Chương = ##, Mục = ###, Điều = ####, còn lại là đoạn văn."""
    import docx
    from docx.table import Table
    from docx.text.paragraph import Paragraph

    tai_lieu = docx.Document(str(tep))
    ra, cho_ten_chuong = [], False
    for e in tai_lieu.element.body.iterchildren():
        if e.tag.endswith("}tbl"):
            hang = [[chuan(o.text).replace("|", "\\|") for o in h.cells] for h in Table(e, tai_lieu).rows]
            if hang:
                dong = ["| " + " | ".join(h) + " |" for h in hang]
                dong.insert(1, "|" + "---|" * len(hang[0]))
                ra.append("\n".join(dong))
            continue
        if not e.tag.endswith("}p"):
            continue
        for chu in Paragraph(e, tai_lieu).text.split("\n"):
            chu = chuan(chu)
            if not chu:
                continue
            if cho_ten_chuong:
                cho_ten_chuong = False
                if not re.match(r"(Mục|Điều) \d+", chu):
                    ra[-1] += ". " + chu
                    continue
            if re.fullmatch(r"(Chương|Phần) [IVXLC\d]+\.?", chu):
                ra.append("## " + chu.rstrip("."))
                cho_ten_chuong = True
            elif re.match(r"(Chương|Phần) [IVXLC]+[.:] ", chu):
                ra.append("## " + chu)
            elif re.match(r"Mục \d+[.:]? ", chu):
                ra.append("### " + chu)
            elif re.match(r"Điều \d+[a-zđ]?[.:] ", chu):
                ra.append("#### " + chu)
            else:
                ra.append(chu)
    return ra


def nap(a):
    ds = doc_danh_muc()
    tep = KHO / ten_tep(a.so)
    if tep.exists() and not a.ghi_de:
        sys.exit(f"Đã có {tep.name}. Thêm --ghi-de để nạp lại (mất các chỗ đã sửa tay).")
    dong = doc_docx(a.tep)
    so_dieu = [re.match(r"#### Điều (\d+)", d).group(1) for d in dong if re.match(r"#### Điều \d+", d)]
    KHO.mkdir(exist_ok=True)
    dau = (f"# {a.loai} số {a.so}: {a.trich_yeu}\n\n"
           f"Cơ quan ban hành: {a.co_quan}. Ngày ban hành: {a.ngay}. Hiệu lực: {a.hieu_luc}.\n")
    tep.write_text(dau + "\n" + "\n\n".join(dong) + "\n", encoding="utf-8", newline="\n")
    cu = next((v for v in ds if v["so"] == a.so), {})
    cu.update(so=a.so, loai=a.loai, co_quan=a.co_quan, ngay_ban_hanh=a.ngay, hieu_luc=a.hieu_luc,
              trich_yeu=a.trich_yeu, tep=tep.name, so_dieu=len(so_dieu))
    for khoa, mac_dinh in (("tinh_trang", "Còn hiệu lực"), ("quan_he", []), ("doi_chieu", "Chưa đối chiếu với bản ký số")):
        cu.setdefault(khoa, mac_dinh)
    if cu not in ds:
        ds.append(cu)
    DANH_MUC.write_text(json.dumps(ds, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"Đã nạp {tep.name}: {len(so_dieu)} điều")
    lech = [i for i, s in enumerate(so_dieu, 1) if int(s) != i]
    if lech:
        print(f"CẢNH BÁO: số điều không liên tục từ điều thứ {lech[0]} (văn bản sửa đổi, hoặc trích thiếu)")


def liet_ke(_a):
    for v in doc_danh_muc():
        print(f"{v['so']} | {v['loai']} ngày {v['ngay_ban_hanh']} | hiệu lực {v['hieu_luc']} | {v['tinh_trang']}"
              f" | {v['so_dieu']} điều | {v['trich_yeu']}")
        for q in v["quan_he"]:
            print("    - " + q)


def cac_so(chuoi):
    ra = set()
    for p in chuoi.split(","):
        dau, _, cuoi = p.strip().partition("-")
        if cuoi:
            ra.update(str(i) for i in range(int(dau), int(cuoi) + 1))
        else:
            ra.add(dau.lower())
    return ra


def tra(a):
    chon = [v for v in doc_danh_muc() if not a.so or v["so"].lower().startswith(a.so.lower())]
    if not chon:
        sys.exit(f"Kho chưa có văn bản {a.so or ''}. Xem danh sách: qppl.py ds")
    can = cac_so(a.dieu) if a.dieu else set()
    tu = chuan(a.tim).lower() if a.tim else None
    co = False
    for v in chon:
        print(f"== {v['so']} (hiệu lực {v['hieu_luc']}; {v['tinh_trang']})")
        dieu = None
        for d in (KHO / v["tep"]).read_text(encoding="utf-8").split("\n"):
            if d.startswith(("## ", "### ")):
                dieu = None
            m = re.match(r"#### Điều (\w+)", d)
            if m:
                dieu = m.group(1).lower()
            if a.muc_luc and d.startswith(("## ", "### ", "#### ")):
                print(d)
                co = True
            elif can and dieu in can and d:
                print(d)
                co = True
            elif tu and tu in d.lower():
                print(f"[Điều {dieu}] {d}" if dieu else d)
                co = True
    if not co:
        sys.exit("Không tìm thấy.")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    con = p.add_subparsers(required=True)
    n = con.add_parser("nap")
    n.add_argument("tep", type=Path)
    for t in ("--so", "--ngay", "--hieu-luc", "--co-quan", "--trich-yeu"):
        n.add_argument(t, required=True)
    n.add_argument("--loai", default="Nghị định")
    n.add_argument("--ghi-de", action="store_true")
    n.set_defaults(ham=nap)
    con.add_parser("ds").set_defaults(ham=liet_ke)
    t = con.add_parser("tra")
    t.add_argument("so", nargs="?")
    cach = t.add_mutually_exclusive_group(required=True)
    cach.add_argument("--dieu")
    cach.add_argument("--tim")
    cach.add_argument("--muc-luc", action="store_true")
    t.set_defaults(ham=tra)
    a = p.parse_args()
    a.ham(a)


if __name__ == "__main__":
    main()
