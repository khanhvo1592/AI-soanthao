# -*- coding: utf-8 -*-
"""Trợ lý AI cho giao diện soạn thảo: gọi Claude CLI (claude -p) đã đăng nhập trên máy.

Mỗi lần gọi, prompt được ghép: thông lệ văn phong Sở + quy ước người dùng ghi dần +
1-2 văn bản mẫu gần nhất trong kho (mau\\) => AI viết bám sát cách thể hiện của Sở.
"""
import json, os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPTS = os.path.dirname(HERE)
SKILL = os.path.dirname(SCRIPTS)
sys.path.insert(0, SCRIPTS)
import hoc_mau, cau_hinh  # noqa: E402
KHO = cau_hinh.KHO
QUY_UOC = cau_hinh.QUY_UOC
SKILL = cau_hinh.RES

LOAI_TEN = {"cong_van": "công văn", "quyet_dinh": "quyết định", "to_trinh": "tờ trình", "ke_hoach": "kế hoạch",
            "bao_cao": "báo cáo", "thong_bao": "thông báo", "giay_moi": "giấy mời", "huong_dan": "hướng dẫn",
            "bien_ban": "biên bản", "chuong_trinh": "chương trình", "phuong_an": "phương án", "de_an": "đề án",
            "quy_che": "quy chế", "ket_luan_giam_dinh": "kết luận giám định tư pháp (giám định tập thể)"}


class LoiAI(Exception):
    pass


def _doc(p):
    try:
        with open(p, encoding="utf-8") as f: return f.read()
    except OSError:
        return ""


def _claude_exe():
    exe = shutil.which("claude")
    for p in (os.path.expandvars(r"%LOCALAPPDATA%\Microsoft\WinGet\Links\claude.exe"),
              os.path.expanduser(r"~\.local\bin\claude.exe")):
        if not exe and os.path.exists(p): exe = p
    if not exe:
        raise LoiAI("Không tìm thấy lệnh 'claude' (Claude Code CLI). Cài bằng: winget install Anthropic.ClaudeCode")
    return exe


def goi_claude(system, prompt, timeout=600):
    """Gọi claude -p không dùng công cụ, trả về văn bản kết quả."""
    with tempfile.TemporaryDirectory() as tmp:
        sp = os.path.join(tmp, "system.md")
        with open(sp, "w", encoding="utf-8") as f: f.write(system)
        cmd = [_claude_exe(), "-p", "--output-format", "json", "--tools", "", "--no-session-persistence",
               "--system-prompt-file", sp]
        model = os.environ.get("SOAN_THAO_MODEL")  # vd: opus / sonnet; để trống = mặc định của tài khoản
        if model: cmd += ["--model", model]
        try:
            r = subprocess.run(cmd, input=prompt.encode("utf-8"), capture_output=True, cwd=tmp, timeout=timeout,
                               creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        except subprocess.TimeoutExpired:
            raise LoiAI("AI phản hồi quá lâu (quá thời gian chờ). Thử lại hoặc rút gọn yêu cầu.")
    out = r.stdout.decode("utf-8", "replace").strip()
    try:
        j = json.loads(out.splitlines()[-1] if out else "{}")
    except json.JSONDecodeError:
        raise LoiAI("Không đọc được phản hồi của Claude CLI: " + (out or r.stderr.decode("utf-8", "replace"))[:400])
    res = j.get("result", "")
    if j.get("is_error"):
        if "login" in res.lower():
            raise LoiAI("Claude CLI chưa đăng nhập. Mở PowerShell, gõ: claude  rồi gõ /login và làm theo hướng dẫn (chỉ cần 1 lần).")
        raise LoiAI("Lỗi từ Claude: " + res[:400])
    return res


def _lay_json(text):
    m = re.search(r"```(?:json)?\s*(.*?)```", text, re.S)
    if m: text = m.group(1)
    a, b = min([i for i in (text.find("{"), text.find("[")) if i >= 0], default=-1), max(text.rfind("}"), text.rfind("]"))
    if a < 0 or b < 0: raise LoiAI("AI không trả về JSON hợp lệ:\n" + text[:300])
    try:
        return json.loads(text[a:b + 1])
    except json.JSONDecodeError as e:
        raise LoiAI(f"AI trả về JSON lỗi ({e}):\n" + text[:300])


def _he_thong():
    c = cau_hinh.doc()
    return f"""Bạn là chuyên viên tham mưu, soạn thảo văn bản hành chính của {c["ten_day_du"]}
(địa danh ghi trên văn bản: {c["dia_danh"]}; ký hiệu viết tắt cơ quan: {c["viet_tat_co_quan"]}). Bạn viết đúng thể thức Nghị định 30/2020/NĐ-CP và BÁM SÁT văn phong, cách diễn đạt,
cấu trúc câu của các văn bản mẫu của Sở được cung cấp. Viết tiếng Việt chuẩn mực hành chính: chính xác, ngắn gọn, khách quan,
không cảm thán, không dùng từ địa phương hay khẩu ngữ. Không bịa số hiệu, ngày tháng, tên người, số liệu: thiếu thì để
"[…]" và ghi vào ghi_chu. Giữ nguyên các trích dẫn nguyên văn (nội dung bài đăng, lời nói) kể cả lỗi chính tả trong đó.

# THÔNG LỆ THAM KHẢO (rút từ văn bản của Sở VHTTDL Cần Thơ; nếu cơ quan khác thì chỉ học văn phong, thay tên cơ quan, người ký theo cấu hình trên)
{_doc(os.path.join(SKILL, "references", "thong-le-so.md"))}

# QUY ƯỚC NGƯỜI DÙNG ĐÃ GHI (ưu tiên cao nhất, ghi đè thông lệ nếu mâu thuẫn)
{_doc(QUY_UOC)}
"""


def _vi_du(loai, yeu_cau, so=2):
    ds = hoc_mau.chon_vi_du(loai, yeu_cau, so)
    out = []
    for o in ds:
        nd = "\n".join(o["noi_dung"])
        if len(nd) > 5000: nd = nd[:5000] + "\n[…]"
        out.append(f"""<van_ban_mau file="{o['file']}" loai="{o['loai']}">
{o['so_ky_hieu']}
Trích yếu: {o['trich_yeu']}
Kính gửi: {'; '.join(o['kinh_gui'])}
--- Nội dung ---
{nd}
--- Nơi nhận: {' '.join(o['noi_nhan'])} | Ký: {' / '.join(o['ky'])}
</van_ban_mau>""")
    return "\n\n".join(out)


CU_PHAP = """Cú pháp từng phần tử của "noi_dung" (mảng):
- chuỗi thường = một đoạn văn (căn đều, thụt đầu dòng)
- "## 1. Tiêu đề mục" = mục in đậm; "### a) …" = tiểu mục đậm nghiêng; "# I. …" = tiêu đề lớn
- "> (Đính kèm …)" = dòng căn giữa in nghiêng
- trong câu có thể dùng **đậm**, *nghiêng*
- bảng: {"bang": [["STT","Nội dung","Ghi chú"],["1","…","…"]], "do_rong": [1.5, 11, 3.5]}
- quyết định: các điều viết "Điều 1. …"
- đoạn cuối kết thúc bằng "./." (vd "… để biết, phối hợp./." hoặc "Trân trọng./.")"""


def soan(loai, yeu_cau, tai_lieu="", spec_hien_tai=None):
    """Soạn trọn văn bản từ ý chính (+ tài liệu gốc). Trả về dict các trường spec + ghi_chu."""
    ten = LOAI_TEN.get(loai, "văn bản")
    hien = ""
    if spec_hien_tai and any(spec_hien_tai.get(k) for k in ("trich_yeu", "noi_dung", "kinh_gui")):
        hien = "\n# BẢN NHÁP HIỆN CÓ (giữ thông tin đúng, cải thiện theo yêu cầu)\n" + json.dumps(
            {k: spec_hien_tai.get(k) for k in ("trich_yeu", "kinh_gui", "can_cu", "noi_dung", "noi_nhan", "ky")},
            ensure_ascii=False, indent=1)
    prompt = f"""# VĂN BẢN MẪU CỦA SỞ (học văn phong, cách mở đầu, kết thúc, độ dài câu)
{_vi_du(loai, yeu_cau + " " + tai_lieu[:500])}

# NHIỆM VỤ
Soạn một {ten} của Sở theo yêu cầu dưới đây.

<yeu_cau>
{yeu_cau}
</yeu_cau>
{f'''<tai_lieu_goc>
{tai_lieu}
</tai_lieu_goc>''' if tai_lieu.strip() else ''}{hien}

# ĐẦU RA
Chỉ trả về MỘT đối tượng JSON (không giải thích ngoài JSON) với các khóa:
"trich_yeu": chuỗi ({'bắt đầu bằng "V/v "' if loai == 'cong_van' else 'dòng tên văn bản sau tên loại, có thể có \\n để ngắt dòng'}),
"kinh_gui": mảng chuỗi ({'[] với quyết định' if loai == 'quyet_dinh' else 'mỗi nơi một phần tử'}),
"can_cu": mảng chuỗi (chỉ với quyết định/tờ trình khi cần; mỗi căn cứ một phần tử, không dấu ; cuối),
"noi_dung": mảng theo cú pháp bên dưới,
"noi_nhan": mảng chuỗi (vd ["Như trên;", "Lưu: VT, TTBCXB."]),
"ky": {{"quyen_han": "KT. GIÁM ĐỐC", "chuc_vu": "PHÓ GIÁM ĐỐC", "ho_ten": "…"}},
"ghi_chu": mảng các điểm người dùng cần kiểm tra/điền (số hiệu chưa rõ, giả định đã dùng…).

{CU_PHAP}"""
    if loai == "ket_luan_giam_dinh":
        prompt = prompt.split("# ĐẦU RA")[0] + f"""
# BIỂU MẪU KẾT LUẬN GIÁM ĐỊNH (bắt buộc theo đúng)
{_doc(os.path.join(SKILL, "references", "ket-luan-giam-dinh.md"))}

# ĐẦU RA
Chỉ trả về MỘT đối tượng JSON với các khóa:
"so_qd_trung_cau": số QĐ trưng cầu (vd "123/QĐ-ANĐT"), phải khớp mục 2c,
"noi_dung": mảng gồm đoạn căn cứ mở đầu rồi đủ 8 mục "## 1. Người giám định tư pháp:" … "## 8. Thời gian, địa điểm hoàn thành việc giám định:",
  tiểu mục "## 7.1. …"; dòng kết luận viết "!! CÓ VI PHẠM." (hoặc "!! KHÔNG …"); gạch đầu dòng bắt đầu "- "; đoạn cuối kết thúc "./.",
"thanh_vien": mảng họ tên các thành viên giám định,
"xac_nhan": câu xác nhận của Sở,
"ky": {{"quyen_han": "KT. GIÁM ĐỐC", "chuc_vu": "PHÓ GIÁM ĐỐC", "ho_ten": "Nguyễn Văn A"}},
"ghi_chu": mảng các điểm cần kiểm tra/điền.
Chỉ kết luận trong phạm vi tài liệu được cung cấp, không kết luận tội danh."""
    kq = _lay_json(goi_claude(_he_thong(), prompt))
    if not isinstance(kq, dict): raise LoiAI("AI trả về sai cấu trúc.")
    return kq


TAC_VU = {
    "van_phong": "Viết lại đoạn văn cho đúng văn phong hành chính của Sở (như văn bản mẫu), giữ nguyên ý và mọi thông tin, số liệu.",
    "rut_gon": "Rút gọn đoạn văn khoảng 30-40%, bỏ từ thừa, gộp ý trùng, vẫn giữ đủ thông tin quan trọng và văn phong Sở.",
    "trang_trong": "Viết lại trang trọng, chặt chẽ hơn, phù hợp gửi cơ quan cấp trên/cơ quan ngoài.",
    "mo_rong": "Viết đầy đủ, chi tiết hơn (khoảng 1,5 lần), bổ sung lập luận hợp lý nhưng không bịa số liệu.",
    "chinh_ta": "Chỉ sửa chính tả, dấu câu, viết hoa theo NĐ 30, ngày tháng dạng dd/mm/yyyy (riêng ngày ban hành ở dòng \"Căn cứ …\" đầu văn bản viết dài \"ngày 24 tháng 6 năm 2026\"); không đổi cách diễn đạt.",
}


def sua_doan(text, tac_vu, yeu_cau_rieng="", ngu_canh=None):
    yc = yeu_cau_rieng.strip() if tac_vu == "tuy_chinh" else TAC_VU.get(tac_vu, TAC_VU["van_phong"])
    nc = ngu_canh or {}
    loai = nc.get("loai", "cong_van")
    prompt = f"""# VĂN BẢN MẪU CỦA SỞ (tham khảo văn phong)
{_vi_du(loai, text, so=1)}

# NGỮ CẢNH VĂN BẢN ĐANG SOẠN
Loại: {LOAI_TEN.get(loai, loai)} | Trích yếu: {nc.get('trich_yeu', '')} | Kính gửi: {nc.get('kinh_gui', '')}
Các đoạn khác (để giữ mạch, KHÔNG sửa):
{chr(10).join('- ' + str(x)[:300] for x in (nc.get('cac_doan') or [])[:12])}

# YÊU CẦU
{yc}

<doan_can_sua>
{text}
</doan_can_sua>

Chỉ trả về JSON: {{"text": "đoạn đã sửa (nhiều đoạn thì ngăn bằng \\n)", "giai_thich": "1 câu ngắn nêu đã sửa gì"}}.
Giữ tiền tố cú pháp nếu có ("## ", "> "), giữ **đậm**/*nghiêng*."""
    kq = _lay_json(goi_claude(_he_thong(), prompt))
    return {"text": str(kq.get("text", "")).strip(), "giai_thich": kq.get("giai_thich", "")}


def ra_soat(spec):
    loai = spec.get("loai", "cong_van")
    prompt = f"""# VĂN BẢN MẪU CỦA SỞ
{_vi_du(loai, spec.get('trich_yeu', ''), so=1)}

# VĂN BẢN CẦN RÀ SOÁT (dạng JSON; "noi_dung" là danh sách đoạn, đánh số từ 1)
{json.dumps({k: spec.get(k) for k in ('loai', 'trich_yeu', 'kinh_gui', 'can_cu', 'noi_dung', 'noi_nhan', 'ky')}, ensure_ascii=False, indent=1)}

# NHIỆM VỤ
Rà soát văn phong, câu chữ, logic, căn cứ, chính tả, cách viết hoa, ngày tháng, sự thống nhất so với văn phong Sở và quy ước.
Không rà lỗi trình bày (font, lề) vì máy đã lo. Chỉ nêu vấn đề thật, tối đa 12 mục, quan trọng trước.
Chỉ trả về JSON: {{"danh_gia": "1-2 câu nhận xét chung", "van_de": [{{"vi_tri": "Đoạn 2 / Trích yếu / Nơi nhận…",
"doan": số thứ tự đoạn hoặc null, "van_de": "…", "de_xuat": "câu/cụm từ thay thế cụ thể"}}]}}"""
    return _lay_json(goi_claude(_he_thong(), prompt))


def ghi_quy_uoc(dong):
    dong = dong.strip().lstrip("-• ").strip()
    if not dong: return
    os.makedirs(KHO, exist_ok=True)
    noi = _doc(QUY_UOC)
    with open(QUY_UOC, "a", encoding="utf-8") as f:
        f.write(("" if noi.endswith("\n") or not noi else "\n") + f"- {dong}\n")
