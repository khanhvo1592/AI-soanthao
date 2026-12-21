# -*- coding: utf-8 -*-
"""Trình khởi chạy ứng dụng "Soạn thảo văn bản".

Chạy máy chủ cục bộ (127.0.0.1) rồi mở giao diện trong cửa sổ ứng dụng riêng của Microsoft Edge
(chế độ --app, không thanh địa chỉ). Tự tắt khi cửa sổ đóng (không còn tín hiệu từ giao diện).
Mở lần hai thì chỉ mở thêm cửa sổ tới máy chủ đang chạy.
"""
import json, os, socket, subprocess, sys, threading, time, traceback, urllib.request, webbrowser

TEN = "SoanThaoVanBan"
FROZEN = getattr(sys, "frozen", False)
LOCAL = os.path.join(os.environ.get("LOCALAPPDATA", os.path.expanduser("~")), TEN)
os.makedirs(LOCAL, exist_ok=True)

if FROZEN or sys.stdout is None:  # ứng dụng cửa sổ: ghi nhật ký ra file
    _log = open(os.path.join(LOCAL, "nhat-ky.txt"), "a", encoding="utf-8", buffering=1)
    sys.stdout = sys.stderr = _log
if not FROZEN:
    goc = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".claude", "skills", "soan-van-ban-so", "scripts")
    sys.path[:0] = [os.path.abspath(goc), os.path.abspath(os.path.join(goc, "giao_dien"))]

CONG = range(8765, 8790)
CHO_TAT = 180  # giây không có tín hiệu từ cửa sổ thì tắt máy chủ


def bao_loi(msg):
    try:
        import ctypes
        ctypes.windll.user32.MessageBoxW(0, msg, "Soạn thảo văn bản", 0x10)
    except Exception:
        print(msg)


def la_app(port):
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{port}/api/ping", timeout=1.5) as r:
            return json.loads(r.read().decode("utf-8")).get("app") == TEN
    except Exception:
        return False


def cong_trong(port):
    with socket.socket() as s:
        try:
            s.bind(("127.0.0.1", port)); return True
        except OSError:
            return False


def tim_edge():
    for p in (r"%ProgramFiles(x86)%\Microsoft\Edge\Application\msedge.exe",
              r"%ProgramFiles%\Microsoft\Edge\Application\msedge.exe",
              r"%LOCALAPPDATA%\Microsoft\Edge\Application\msedge.exe"):
        p = os.path.expandvars(p)
        if os.path.exists(p): return p
    return None


def mo_cua_so(port):
    url = f"http://127.0.0.1:{port}/"
    edge = tim_edge()
    if edge:
        subprocess.Popen([edge, f"--app={url}", f"--user-data-dir={os.path.join(LOCAL, 'Edge')}",
                          "--window-size=1440,920", "--no-first-run", "--no-default-browser-check",
                          "--disable-features=Translate,msEdgeSidebarV2"], close_fds=True)
    else:
        webbrowser.open(url)


def main():
    print(time.strftime("\n=== %Y-%m-%d %H:%M:%S khởi động"), "frozen" if FROZEN else "dev")
    for p in CONG:  # đã có phiên đang chạy -> chỉ mở thêm cửa sổ (chỉ hỏi cổng đang bị chiếm)
        if not cong_trong(p) and la_app(p):
            mo_cua_so(p); return
    port = next((p for p in CONG if cong_trong(p)), None)
    if port is None:
        return bao_loi("Không tìm được cổng trống (8765–8789) để chạy ứng dụng.")
    import server  # noqa: E402  (nhập sau khi đặt sys.path / nhật ký)
    srv = server.tao_server(port)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    print("máy chủ:", port, "| dữ liệu:", server.cau_hinh.DATA)
    mo_cua_so(port)
    server.LAN_PING[0] = time.time() + 60  # cho cửa sổ thời gian mở
    while time.time() - server.LAN_PING[0] < CHO_TAT:
        time.sleep(5)
    print("không còn cửa sổ nào — tắt")
    srv.shutdown()


if __name__ == "__main__":
    try:
        main()
    except Exception:
        traceback.print_exc()
        bao_loi("Ứng dụng gặp lỗi khi khởi động:\n\n" + traceback.format_exc()[-1500:] +
                f"\n\nNhật ký: {os.path.join(LOCAL, 'nhat-ky.txt')}")
