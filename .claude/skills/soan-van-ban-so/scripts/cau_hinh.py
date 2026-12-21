# -*- coding: utf-8 -*-
"""Đường dẫn dữ liệu và cấu hình cơ quan (dùng chung cho script, giao diện và bản đóng gói .exe).

- Chạy từ mã nguồn: dữ liệu ở thư mục gốc kho mã (thư mục chứa .claude\\).
- Chạy bản cài (.exe): dữ liệu mặc định ở Documents\\SoanThaoVanBan; đổi được trong
  Tệp > Cài đặt (lưu vị trí ở %APPDATA%\\SoanThaoVanBan\\vi-tri.json).
- Biến môi trường SOAN_THAO_DATA ghi đè tất cả.
"""
import json, os, shutil, sys

FROZEN = getattr(sys, "frozen", False)
# Thư mục tài nguyên chỉ đọc (mẫu vi-du, references, giao diện)
RES = getattr(sys, "_MEIPASS", None) or os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APPDATA = os.path.join(os.environ.get("APPDATA", os.path.expanduser("~")), "SoanThaoVanBan")
VI_TRI = os.path.join(APPDATA, "vi-tri.json")
# Thư mục gốc kho mã: scripts -> soan-van-ban-so -> skills -> .claude -> gốc
GOC_MA = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))


def _documents():
    try:
        from win32com.shell import shell, shellcon
        return shell.SHGetFolderPath(0, shellcon.CSIDL_PERSONAL, None, 0)
    except Exception:
        return os.path.join(os.path.expanduser("~"), "Documents")


def thu_muc_mac_dinh():
    return os.path.join(_documents(), "SoanThaoVanBan") if FROZEN else GOC_MA


def thu_muc_du_lieu():
    if os.environ.get("SOAN_THAO_DATA"):
        return os.environ["SOAN_THAO_DATA"]
    try:
        with open(VI_TRI, encoding="utf-8") as f:
            p = json.load(f).get("du_lieu")
            if p: return p
    except (OSError, ValueError):
        pass
    return thu_muc_mac_dinh()


def dat_thu_muc_du_lieu(p):
    os.makedirs(APPDATA, exist_ok=True)
    with open(VI_TRI, "w", encoding="utf-8") as f:
        json.dump({"du_lieu": p}, f, ensure_ascii=False, indent=2)


DATA = thu_muc_du_lieu()
VAN_BAN = os.path.join(DATA, "van-ban")
MAU = os.path.join(DATA, "mau")
MAU_GD = os.path.join(DATA, "mau-giam-dinh")
KHO = os.path.join(DATA, "kho-van-phong")
QUY_UOC = os.path.join(KHO, "quy-uoc.md")
CHI_MUC = os.path.join(KHO, "chi-muc.json")
FILE_CAU_HINH = os.path.join(DATA, "cau-hinh.json")
VI_DU = os.path.join(RES, "vi-du")
REFS = os.path.join(RES, "references")


def khoi_tao():
    """Tạo cây thư mục dữ liệu; lần đầu chép quy ước mẫu."""
    for d in (VAN_BAN, MAU, KHO):
        os.makedirs(d, exist_ok=True)
    if not os.path.exists(QUY_UOC):
        seed = os.path.join(RES, "du-lieu-mau", "quy-uoc.md")
        if os.path.exists(seed): shutil.copy2(seed, QUY_UOC)


# ---------------- cấu hình cơ quan ----------------
MAC_DINH = {
    "co_quan_chu_quan": "UBND TỈNH X",
    "co_quan": ["SỞ Y"],
    "ten_day_du": "Sở Y tỉnh X",
    "viet_tat_co_quan": "SY",
    "dia_danh": "X",
    "do_dai_gach": 2.3,
    "co_quan_kl": ["SỞ Y", "TỈNH X"],
    "thu_truong": "GIÁM ĐỐC",
    "pho_thu_truong": "PHÓ GIÁM ĐỐC",
    "phong": ["VP", "P1"],
    "phong_mac_dinh": "VP",
    "nguoi_ky": [
        {"quyen_han": "KT. GIÁM ĐỐC", "chuc_vu": "PHÓ GIÁM ĐỐC", "ho_ten": "Nguyễn Văn A"},
        {"quyen_han": "", "chuc_vu": "GIÁM ĐỐC", "ho_ten": "Trần Văn B"},
        {"quyen_han": "TL. GIÁM ĐỐC", "chuc_vu": "CHÁNH VĂN PHÒNG", "ho_ten": ""}],
    "noi_nhan_mac_dinh": ["Như trên;", "Lưu: VT, VP."],
    "thanh_vien_giam_dinh": ["Lê Thị C", "Phạm Thị D"],
    "dia_chi": "số …, đường …, phường …, tỉnh X",
}


def doc():
    """Cấu hình cơ quan hiện hành (đọc lại mỗi lần gọi để áp dụng ngay khi người dùng sửa)."""
    cfg = dict(MAC_DINH)
    try:
        with open(FILE_CAU_HINH, encoding="utf-8") as f:
            cfg.update({k: v for k, v in json.load(f).items() if v not in (None, "")})
    except (OSError, ValueError):
        pass
    return cfg


def ghi(cfg):
    os.makedirs(DATA, exist_ok=True)
    sach = {k: cfg[k] for k in MAC_DINH if k in cfg}
    with open(FILE_CAU_HINH, "w", encoding="utf-8") as f:
        json.dump(sach, f, ensure_ascii=False, indent=2)
    return doc()


def cho_van_ban():
    """Các giá trị mặc định cho tao_van_ban (spec có thì spec thắng)."""
    c = doc()
    tq = [f"{c['thu_truong']} {c['co_quan_kl'][0]}".strip()] + list(c["co_quan_kl"][1:])
    return {"co_quan_chu_quan": c["co_quan_chu_quan"], "co_quan": c["co_quan"], "dia_danh": c["dia_danh"],
            "viet_tat_co_quan": c["viet_tat_co_quan"], "_do_dai_gach_cq": c["do_dai_gach"],
            "co_quan_kl": c["co_quan_kl"], "tham_quyen": tq,
            "tieu_de_xac_nhan": [f"XÁC NHẬN CỦA {c['co_quan_kl'][0]}"] + list(c["co_quan_kl"][1:])}
