# -*- coding: utf-8 -*-
"""Giao diện soạn thảo văn bản (chạy cục bộ): sửa nội dung, xem trước, xuất .docx đúng thể thức.

Chạy:  python server.py [thu_muc_van_ban] [cong]
Mặc định thư mục <dữ liệu>\\van-ban, cổng 8765 -> mở http://127.0.0.1:8765
"""
import glob, io, json, os, shutil, sys, tempfile, threading, time, webbrowser, contextlib
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
from urllib.parse import urlparse, parse_qs, quote

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPTS = os.path.dirname(HERE)
SKILL = os.path.dirname(SCRIPTS)
sys.path.insert(0, SCRIPTS)
import base64  # noqa: E402
import tao_van_ban, kiem_tra, hoc_mau, cau_hinh  # noqa: E402
sys.path.insert(0, HERE)
import ai  # noqa: E402

ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
VB_DIR = os.path.abspath(ARGS[0]) if len(ARGS) > 0 else cau_hinh.VAN_BAN
PORT = int(ARGS[1]) if len(ARGS) > 1 else 8765
MAU_DIR = cau_hinh.VI_DU
GIAO_DIEN = os.path.join(cau_hinh.RES, "giao_dien") if cau_hinh.FROZEN else HERE
PHIEN_BAN = "1.0.1"
LAN_PING = [time.time()]
cau_hinh.khoi_tao()
PREVIEW_DIR = os.path.join(tempfile.gettempdir(), "soan_van_ban_xem_truoc")
os.makedirs(VB_DIR, exist_ok=True); os.makedirs(PREVIEW_DIR, exist_ok=True)
WORD_LOCK = threading.Lock()


def safe_path(p, must_exist=False):
    """Chỉ cho phép file .json trong thư mục văn bản hoặc thư mục mẫu."""
    full = os.path.abspath(p if os.path.isabs(p) else os.path.join(VB_DIR, p))
    if not any(full.startswith(d + os.sep) for d in (VB_DIR, MAU_DIR)):
        raise ValueError("Đường dẫn ngoài thư mục cho phép")
    if must_exist and not os.path.exists(full):
        raise ValueError("Không tìm thấy file")
    return full


def run_check(docx):
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        n = kiem_tra.main(docx)
    lines = [l for l in buf.getvalue().splitlines() if l.startswith("[")]
    return {"so_loi": n, "dong": lines}


def build_docx(spec, json_path):
    out = os.path.splitext(json_path)[0] + ".docx"
    try:
        tao_van_ban.build(spec, out)
    except PermissionError:  # file đang mở trong Word -> lưu tên khác
        out = os.path.splitext(json_path)[0] + time.strftime(" (%H%M%S)") + ".docx"
        tao_van_ban.build(spec, out)
    return out


def render_pngs(spec):
    import pymupdf, win32com.client, pythoncom
    for f in glob.glob(os.path.join(PREVIEW_DIR, "*")):
        try: os.remove(f)
        except OSError: pass
    stamp = str(int(time.time() * 1000))
    docx = os.path.join(PREVIEW_DIR, f"xem_{stamp}.docx"); pdf = docx[:-5] + ".pdf"
    tao_van_ban.build(spec, docx)
    with WORD_LOCK:
        pythoncom.CoInitialize()
        w = win32com.client.DispatchEx("Word.Application"); w.Visible = False; w.DisplayAlerts = 0
        try:
            d = w.Documents.Open(docx, ReadOnly=True, AddToRecentFiles=False)
            d.SaveAs2(pdf, FileFormat=17); d.Close(False)
        finally:
            w.Quit(); pythoncom.CoUninitialize()
    pages = []
    for i, page in enumerate(pymupdf.open(pdf)):
        png = f"xem_{stamp}_{i + 1}.png"
        page.get_pixmap(dpi=110).save(os.path.join(PREVIEW_DIR, png)); pages.append("/anh/" + png)
    return pages, docx


def chon_thu_muc(hien_tai=""):
    """Hộp thoại chọn thư mục của Windows (chạy ở máy người dùng)."""
    try:
        import pythoncom
        from win32com.shell import shell, shellcon
        pythoncom.CoInitialize()
        pidl, _, _ = shell.SHBrowseForFolder(0, None, "Chọn thư mục dữ liệu", shellcon.BIF_NEWDIALOGSTYLE | shellcon.BIF_RETURNONLYFSDIRS)
        if not pidl: return ""
        p = shell.SHGetPathFromIDListW(pidl) if hasattr(shell, "SHGetPathFromIDListW") else shell.SHGetPathFromIDList(pidl)
        return p.decode("mbcs") if isinstance(p, bytes) else p
    except Exception:
        return ""


class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass

    def send(self, code, body, ctype="application/json; charset=utf-8"):
        if isinstance(body, (dict, list)): body = json.dumps(body, ensure_ascii=False).encode("utf-8")
        elif isinstance(body, str): body = body.encode("utf-8")
        self.send_response(code); self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body))); self.send_header("Cache-Control", "no-store")
        self.end_headers(); self.wfile.write(body)

    def body(self):
        n = int(self.headers.get("Content-Length", 0))
        return json.loads(self.rfile.read(n).decode("utf-8")) if n else {}

    def do_GET(self):
        u = urlparse(self.path); q = parse_qs(u.query)
        try:
            if u.path in ("/", "/index.html"):
                with open(os.path.join(GIAO_DIEN, "index.html"), encoding="utf-8") as f:
                    return self.send(200, f.read(), "text/html; charset=utf-8")
            if u.path == "/favicon.ico":
                with open(os.path.join(GIAO_DIEN, "app.ico"), "rb") as fh:
                    return self.send(200, fh.read(), "image/x-icon")
            if u.path == "/api/ping":
                LAN_PING[0] = time.time()
                return self.send(200, {"app": "SoanThaoVanBan", "phien_ban": PHIEN_BAN})
            if u.path == "/api/cau-hinh":
                return self.send(200, {"cau_hinh": cau_hinh.doc(), "du_lieu": cau_hinh.DATA, "van_ban": VB_DIR,
                                       "du_lieu_mac_dinh": cau_hinh.thu_muc_mac_dinh(), "phien_ban": PHIEN_BAN,
                                       "dong_goi": cau_hinh.FROZEN})
            if u.path == "/api/danh-sach":
                vb = sorted(glob.glob(os.path.join(VB_DIR, "*.json")), key=os.path.getmtime, reverse=True)
                mau = sorted(glob.glob(os.path.join(MAU_DIR, "*.json")))
                return self.send(200, {"thu_muc": VB_DIR,
                                       "van_ban": [os.path.basename(x) for x in vb],
                                       "mau": [x for x in mau]})
            if u.path == "/api/mo":
                p = safe_path(q["path"][0], True)
                with open(p, encoding="utf-8") as f:
                    return self.send(200, {"path": p, "spec": json.load(f)})
            if u.path == "/api/kho":
                ds = []
                if os.path.exists(hoc_mau.CHI_MUC):
                    with open(hoc_mau.CHI_MUC, encoding="utf-8") as f:
                        ds = [{"file": o["file"], "loai": o["loai"], "trich_yeu": o["trich_yeu"]} for o in json.load(f)]
                return self.send(200, {"mau": ds, "thu_muc_mau": hoc_mau.MAU, "quy_uoc": ai._doc(ai.QUY_UOC)})
            if u.path.startswith("/anh/"):
                f = os.path.join(PREVIEW_DIR, os.path.basename(u.path))
                with open(f, "rb") as fh:
                    return self.send(200, fh.read(), "image/png")
            self.send(404, {"loi": "Không có"})
        except Exception as e:
            self.send(400, {"loi": str(e)})

    def do_POST(self):
        u = urlparse(self.path)
        try:
            b = self.body()
            if u.path == "/api/luu":
                p = safe_path(b["path"])
                if p.startswith(MAU_DIR + os.sep): raise ValueError("Không ghi đè file mẫu — hãy 'Lưu thành' tên mới")
                with open(p, "w", encoding="utf-8") as f:
                    json.dump(b["spec"], f, ensure_ascii=False, indent=2)
                return self.send(200, {"path": p})
            if u.path == "/api/xuat":
                p = safe_path(b["path"])
                if p.startswith(MAU_DIR + os.sep): raise ValueError("Hãy 'Lưu thành' tên mới trước khi xuất")
                with open(p, "w", encoding="utf-8") as f:
                    json.dump(b["spec"], f, ensure_ascii=False, indent=2)
                out = build_docx(b["spec"], p)
                return self.send(200, {"docx": out, "kiem_tra": run_check(out)})
            if u.path == "/api/xem-word":
                pages, docx = render_pngs(b["spec"])
                return self.send(200, {"trang": pages, "kiem_tra": run_check(docx)})
            if u.path == "/api/mo-word":
                p = os.path.abspath(b["docx"])
                if not p.startswith(VB_DIR + os.sep): raise ValueError("Đường dẫn không hợp lệ")
                os.startfile(p); return self.send(200, {"ok": True})
            if u.path == "/api/mo-thu-muc":
                os.startfile(VB_DIR); return self.send(200, {"ok": True})
            if u.path == "/api/cau-hinh":
                return self.send(200, {"cau_hinh": cau_hinh.ghi(b.get("cau_hinh", {}))})
            if u.path == "/api/du-lieu":
                p = os.path.abspath(b["path"].strip())
                os.makedirs(p, exist_ok=True)
                cau_hinh.dat_thu_muc_du_lieu(p)
                return self.send(200, {"ok": True, "can_khoi_dong_lai": p != cau_hinh.DATA})
            if u.path == "/api/chon-thu-muc":
                return self.send(200, {"path": chon_thu_muc(b.get("hien_tai", ""))})
            # ---------- AI ----------
            if u.path == "/api/ai/soan":
                return self.send(200, ai.soan(b.get("loai", "cong_van"), b.get("yeu_cau", ""),
                                              b.get("tai_lieu", ""), b.get("spec")))
            if u.path == "/api/ai/sua":
                return self.send(200, ai.sua_doan(b["text"], b.get("tac_vu", "van_phong"),
                                                  b.get("yeu_cau", ""), b.get("ngu_canh")))
            if u.path == "/api/ai/ra-soat":
                return self.send(200, ai.ra_soat(b["spec"]))
            # ---------- kho văn phong ----------
            if u.path == "/api/kho/quy-uoc":
                os.makedirs(ai.KHO, exist_ok=True)
                with open(ai.QUY_UOC, "w", encoding="utf-8") as f: f.write(b.get("text", ""))
                return self.send(200, {"ok": True})
            if u.path == "/api/kho/ghi-nho":
                ai.ghi_quy_uoc(b.get("dong", "")); return self.send(200, {"ok": True})
            if u.path == "/api/kho/them-mau":
                ten = os.path.basename(b["ten"])
                if not ten.lower().endswith((".docx", ".doc")): raise ValueError("Chỉ nhận file .docx hoặc .doc")
                with open(os.path.join(hoc_mau.MAU, ten), "wb") as f: f.write(base64.b64decode(b["data"]))
                ds = hoc_mau.hoc(); return self.send(200, {"so_mau": len(ds)})
            if u.path == "/api/kho/luu-lam-mau":
                p = os.path.abspath(b["docx"])
                if not p.startswith(VB_DIR + os.sep): raise ValueError("Đường dẫn không hợp lệ")
                shutil.copy2(p, os.path.join(hoc_mau.MAU, "VB_" + os.path.basename(p)))
                ds = hoc_mau.hoc(); return self.send(200, {"so_mau": len(ds)})
            self.send(404, {"loi": "Không có"})
        except ai.LoiAI as e:
            self.send(400, {"loi": str(e)})
        except Exception as e:
            self.send(400, {"loi": f"{type(e).__name__}: {e}"})


def tao_server(port):
    return ThreadingHTTPServer(("127.0.0.1", port), H)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    url = f"http://127.0.0.1:{PORT}"
    srv = tao_server(PORT)
    print(f"Giao diện soạn thảo: {url}   (thư mục văn bản: {VB_DIR})  — Ctrl+C để dừng")
    if "--khong-mo" not in sys.argv:
        threading.Timer(0.8, lambda: webbrowser.open(url)).start()
    srv.serve_forever()
