//! Trợ lý AI: gọi Claude CLI (`claude -p`) đã đăng nhập trên máy.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use regex::Regex;
use serde_json::{json, Value};

use vanban_core::HoSoCoQuan;

use crate::duong_dan::DuongDan;
use crate::kho::{chon_vi_du, MauVanBan};
use crate::loi::LoiAi;

const CU_PHAP: &str = r####"Cú pháp từng phần tử của "noi_dung" (mảng):
- chuỗi thường = một đoạn văn (căn đều, thụt đầu dòng)
- "## 1. Tiêu đề mục" = mục in đậm; "### a) …" = tiểu mục đậm nghiêng; "# I. …" = tiêu đề lớn
- "> (Đính kèm …)" = dòng căn giữa in nghiêng
- trong câu có thể dùng **đậm**, *nghiêng*
- bảng: {"bang": [["STT","Nội dung","Ghi chú"],["1","…","…"]], "do_rong": [1.5, 11, 3.5]}; bảng rộng (từ 7 cột) thêm "ngang": true để đặt trên trang giấy ngang
- quyết định: các điều viết "Điều 1. …"
- viện dẫn văn bản: lần đầu ghi đủ tên loại, số ký hiệu, ngày ban hành, cơ quan ban hành, trích yếu; các lần sau chỉ ghi tên loại và số, ký hiệu; luật, pháp lệnh chỉ ghi tên
- đoạn cuối kết thúc bằng "./." (vd "… để biết, phối hợp./." hoặc "Trân trọng./.")"####;

fn ten_loai(loai: &str) -> &str {
    match loai {
        "cong_van" => "công văn",
        "quyet_dinh" => "quyết định",
        "to_trinh" => "tờ trình",
        "ke_hoach" => "kế hoạch",
        "bao_cao" => "báo cáo",
        "thong_bao" => "thông báo",
        "giay_moi" => "giấy mời",
        "huong_dan" => "hướng dẫn",
        "bien_ban" => "biên bản",
        "chuong_trinh" => "chương trình",
        "phuong_an" => "phương án",
        "de_an" => "đề án",
        "quy_che" => "quy chế",
        "ket_luan_giam_dinh" => "kết luận giám định tư pháp (giám định tập thể)",
        other => other,
    }
}

fn claude_exe() -> Result<PathBuf, LoiAi> {
    if let Ok(p) = which("claude") {
        return Ok(p);
    }
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
    for p in [local.join(r"Microsoft\WinGet\Links\claude.exe"), dirs_home().join(r".local\bin\claude.exe")] {
        if p.exists() {
            return Ok(p);
        }
    }
    Err(LoiAi::ThongBao("Không tìm thấy lệnh 'claude' (Claude Code CLI). Cài bằng: winget install Anthropic.ClaudeCode".into()))
}

fn dirs_home() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn which(ten: &str) -> Result<PathBuf, ()> {
    let path = std::env::var_os("PATH").ok_or(())?;
    for dir in std::env::split_paths(&path) {
        for ext in ["", ".exe", ".cmd", ".bat"] {
            let p = dir.join(format!("{ten}{ext}"));
            if p.exists() {
                return Ok(p);
            }
        }
    }
    Err(())
}

fn goi_claude(system: &str, prompt: &str) -> Result<String, LoiAi> {
    let tmp = std::env::temp_dir().join(format!("soanthao-ai-{}", std::process::id()));
    std::fs::create_dir_all(&tmp)?;
    let sp = tmp.join("system.md");
    std::fs::write(&sp, system)?;
    let mut cmd = Command::new(claude_exe()?);
    cmd.args(["-p", "--output-format", "json", "--tools", "", "--no-session-persistence", "--system-prompt-file"])
        .arg(&sp)
        .current_dir(&tmp)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Ok(model) = std::env::var("SOAN_THAO_MODEL") {
        if !model.is_empty() {
            cmd.args(["--model", &model]);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| LoiAi::ThongBao(format!("Không chạy được Claude CLI: {e}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(prompt.as_bytes())?;
    }
    let out = child.wait_with_output()?;
    let _ = std::fs::remove_dir_all(&tmp);
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let dong = stdout.lines().last().unwrap_or("{}");
    let j: Value = serde_json::from_str(dong).map_err(|_| {
        LoiAi::ThongBao(format!(
            "Không đọc được phản hồi của Claude CLI: {}",
            if stdout.is_empty() { String::from_utf8_lossy(&out.stderr).into_owned() } else { stdout.clone() }.chars().take(400).collect::<String>()
        ))
    })?;
    let res = j.get("result").and_then(|x| x.as_str()).unwrap_or("").to_string();
    if j.get("is_error").and_then(|x| x.as_bool()).unwrap_or(false) {
        if res.to_lowercase().contains("login") {
            return Err(LoiAi::ThongBao(
                "Claude CLI chưa đăng nhập. Mở PowerShell, gõ: claude  rồi gõ /login và làm theo hướng dẫn (chỉ cần 1 lần).".into(),
            ));
        }
        return Err(LoiAi::ThongBao(format!("Lỗi từ Claude: {}", res.chars().take(400).collect::<String>())));
    }
    let _ = Duration::from_secs(600);
    Ok(res)
}

fn lay_json(text: &str) -> Result<Value, LoiAi> {
    let mut text = text.to_string();
    if let Some(c) = Regex::new(r"(?s)```(?:json)?\s*(.*?)```").unwrap().captures(&text) {
        text = c[1].to_string();
    }
    let a = [text.find('{'), text.find('[')].into_iter().flatten().min().unwrap_or(usize::MAX);
    let b = [text.rfind('}'), text.rfind(']')].into_iter().flatten().max();
    let Some(b) = b else {
        return Err(LoiAi::ThongBao(format!("AI không trả về JSON hợp lệ:\n{}", text.chars().take(300).collect::<String>())));
    };
    if a == usize::MAX {
        return Err(LoiAi::ThongBao(format!("AI không trả về JSON hợp lệ:\n{}", text.chars().take(300).collect::<String>())));
    }
    serde_json::from_str(&text[a..=b]).map_err(|e| LoiAi::ThongBao(format!("AI trả về JSON lỗi ({e}):\n{}", text.chars().take(300).collect::<String>())))
}

fn he_thong(dd: &DuongDan, hs: &HoSoCoQuan) -> String {
    format!(
        "Bạn là chuyên viên tham mưu, soạn thảo văn bản hành chính của {}\n\
(địa danh ghi trên văn bản: {}; ký hiệu viết tắt cơ quan: {}). Bạn viết đúng thể thức Nghị định 30/2020/NĐ-CP và BÁM SÁT văn phong, cách diễn đạt,\n\
cấu trúc câu của các văn bản mẫu của Sở được cung cấp. Viết tiếng Việt chuẩn mực hành chính: chính xác, ngắn gọn, khách quan,\n\
không cảm thán, không dùng từ địa phương hay khẩu ngữ. Không bịa số hiệu, ngày tháng, tên người, số liệu: thiếu thì để\n\
\"[…]\" và ghi vào ghi_chu. Giữ nguyên các trích dẫn nguyên văn (nội dung bài đăng, lời nói) kể cả lỗi chính tả trong đó.\n\
\n\
# THÔNG LỆ THAM KHẢO (rút từ văn bản của Sở VHTTDL Cần Thơ; nếu cơ quan khác thì chỉ học văn phong, thay tên cơ quan, người ký theo cấu hình trên)\n\
{}\n\
\n\
# QUY ƯỚC NGƯỜI DÙNG ĐÃ GHI (ưu tiên cao nhất, ghi đè thông lệ nếu mâu thuẫn)\n\
{}\n",
        hs.ten_day_du,
        hs.dia_danh,
        hs.viet_tat_co_quan,
        dd.doc_tai_nguyen("references/thong-le-so.md"),
        std::fs::read_to_string(&dd.quy_uoc).unwrap_or_default()
    )
}

fn vi_du(ds: &[MauVanBan]) -> String {
    ds.iter()
        .map(|o| {
            let mut nd = o.noi_dung.join("\n");
            if nd.len() > 5000 {
                nd = nd.chars().take(5000).collect::<String>() + "\n[…]";
            }
            format!(
                "<van_ban_mau file=\"{}\" loai=\"{}\">\n{}\nTrích yếu: {}\nKính gửi: {}\n--- Nội dung ---\n{}\n--- Nơi nhận: {} | Ký: {}\n</van_ban_mau>",
                o.file,
                o.loai,
                o.so_ky_hieu,
                o.trich_yeu,
                o.kinh_gui.join("; "),
                nd,
                o.noi_nhan.join(" "),
                o.ky.join(" / ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Soạn trọn văn bản từ ý chính.
pub fn soan(dd: &DuongDan, hs: &HoSoCoQuan, loai: &str, yeu_cau: &str, tai_lieu: &str, spec_hien_tai: Option<&Value>) -> Result<Value, LoiAi> {
    let ten = ten_loai(loai);
    let mut hien = String::new();
    if let Some(spec) = spec_hien_tai {
        let co = ["trich_yeu", "noi_dung", "kinh_gui"].iter().any(|k| {
            spec.get(*k).is_some_and(|v| match v {
                Value::Null => false,
                Value::String(s) => !s.is_empty(),
                Value::Array(a) => !a.is_empty(),
                _ => true,
            })
        });
        if co {
            let gon = json!({
                "trich_yeu": spec.get("trich_yeu"),
                "kinh_gui": spec.get("kinh_gui"),
                "can_cu": spec.get("can_cu"),
                "noi_dung": spec.get("noi_dung"),
                "noi_nhan": spec.get("noi_nhan"),
                "ky": spec.get("ky"),
                "phu_luc": spec.get("phu_luc"),
            });
            hien = format!("\n# BẢN NHÁP HIỆN CÓ (giữ thông tin đúng, cải thiện theo yêu cầu)\n{}", serde_json::to_string_pretty(&gon)?);
        }
    }
    let mau = vi_du(&chon_vi_du(dd, loai, &format!("{yeu_cau} {}", tai_lieu.chars().take(500).collect::<String>()), 2)?);
    let tai = if tai_lieu.trim().is_empty() { String::new() } else { format!("<tai_lieu_goc>\n{tai_lieu}\n</tai_lieu_goc>") };
    let mut prompt = format!(
        "# VĂN BẢN MẪU CỦA SỞ (học văn phong, cách mở đầu, kết thúc, độ dài câu)\n{mau}\n\n\
# NHIỆM VỤ\nSoạn một {ten} của Sở theo yêu cầu dưới đây.\n\n\
<yeu_cau>\n{yeu_cau}\n</yeu_cau>\n{tai}{hien}\n\n\
# ĐẦU RA\nChỉ trả về MỘT đối tượng JSON (không giải thích ngoài JSON) với các khóa:\n\
\"trich_yeu\": chuỗi ({trich}),\n\
\"kinh_gui\": mảng chuỗi ({kg}),\n\
\"can_cu\": mảng chuỗi (chỉ với quyết định/tờ trình khi cần; mỗi căn cứ một phần tử, không dấu ; cuối),\n\
\"noi_dung\": mảng theo cú pháp bên dưới,\n\
\"noi_nhan\": mảng chuỗi (vd [\"Như trên;\", \"Lưu: VT, TTBCXB.\"]),\n\
\"ky\": {{\"quyen_han\": \"KT. GIÁM ĐỐC\", \"chuc_vu\": \"PHÓ GIÁM ĐỐC\", \"ho_ten\": \"…\"}},\n\
\"phu_luc\": mảng phụ lục, chỉ khi yêu cầu có phụ lục hoặc bảng, danh sách dài không tiện để trong nội dung; mỗi phụ lục {{\"ten\": \"Tên phụ lục\", \"ngang\": false, \"noi_dung\": [như \"noi_dung\"]}}; không tự ghi số thứ tự hay dòng \"Kèm theo\"; trong \"noi_dung\" của văn bản phải có câu dẫn tới phụ lục,\n\
\"ghi_chu\": mảng các điểm người dùng cần kiểm tra/điền (số hiệu chưa rõ, giả định đã dùng…).\n\n\
{CU_PHAP}",
        trich = if loai == "cong_van" { "bắt đầu bằng \"V/v \"" } else { "dòng tên văn bản sau tên loại, có thể có \\n để ngắt dòng" },
        kg = if loai == "quyet_dinh" { "[] với quyết định" } else { "mỗi nơi một phần tử" },
    );
    if loai == "ket_luan_giam_dinh" {
        prompt = prompt.split("# ĐẦU RA").next().unwrap_or(&prompt).to_string()
            + &format!(
                "# BIỂU MẪU KẾT LUẬN GIÁM ĐỊNH (bắt buộc theo đúng)\n{}\n\n\
# ĐẦU RA\nChỉ trả về MỘT đối tượng JSON với các khóa:\n\
\"so_qd_trung_cau\": số QĐ trưng cầu (vd \"123/QĐ-ANĐT\"), phải khớp mục 2c,\n\
\"noi_dung\": mảng gồm đoạn căn cứ mở đầu rồi đủ 8 mục \"## 1. Người giám định tư pháp:\" … \"## 8. Thời gian, địa điểm hoàn thành việc giám định:\",\n\
  tiểu mục \"## 7.1. …\"; dòng kết luận viết \"!! CÓ VI PHẠM.\" (hoặc \"!! KHÔNG …\"); gạch đầu dòng bắt đầu \"- \"; đoạn cuối kết thúc \"./.\"\n\
\"thanh_vien\": mảng họ tên các thành viên giám định,\n\
\"xac_nhan\": câu xác nhận của Sở,\n\
\"ky\": {{\"quyen_han\": \"KT. GIÁM ĐỐC\", \"chuc_vu\": \"PHÓ GIÁM ĐỐC\", \"ho_ten\": \"Nguyễn Văn A\"}},\n\
\"ghi_chu\": mảng các điểm cần kiểm tra/điền.\n\
Chỉ kết luận trong phạm vi tài liệu được cung cấp, không kết luận tội danh.",
                dd.doc_tai_nguyen("references/ket-luan-giam-dinh.md")
            );
    }
    let kq = lay_json(&goi_claude(&he_thong(dd, hs), &prompt)?)?;
    if !kq.is_object() {
        return Err(LoiAi::ThongBao("AI trả về sai cấu trúc.".into()));
    }
    Ok(kq)
}

fn tac_vu(ma: &str) -> &'static str {
    match ma {
        "rut_gon" => "Rút gọn đoạn văn khoảng 30-40%, bỏ từ thừa, gộp ý trùng, vẫn giữ đủ thông tin quan trọng và văn phong Sở.",
        "trang_trong" => "Viết lại trang trọng, chặt chẽ hơn, phù hợp gửi cơ quan cấp trên/cơ quan ngoài.",
        "mo_rong" => "Viết đầy đủ, chi tiết hơn (khoảng 1,5 lần), bổ sung lập luận hợp lý nhưng không bịa số liệu.",
        "chinh_ta" => "Chỉ sửa chính tả, dấu câu, viết hoa theo NĐ 30, ngày tháng dạng dd/mm/yyyy; không đổi cách diễn đạt.",
        _ => "Viết lại đoạn văn cho đúng văn phong hành chính của Sở (như văn bản mẫu), giữ nguyên ý và mọi thông tin, số liệu.",
    }
}

/// Sửa một đoạn theo tác vụ.
pub fn sua_doan(dd: &DuongDan, hs: &HoSoCoQuan, text: &str, tac_vu_ma: &str, yeu_cau_rieng: &str, ngu_canh: Option<&Value>) -> Result<Value, LoiAi> {
    let yc = if tac_vu_ma == "tuy_chinh" { yeu_cau_rieng.trim().to_string() } else { tac_vu(tac_vu_ma).to_string() };
    let nc = ngu_canh.cloned().unwrap_or(json!({}));
    let loai = nc.get("loai").and_then(|x| x.as_str()).unwrap_or("cong_van");
    let cac = nc.get("cac_doan").and_then(|x| x.as_array()).cloned().unwrap_or_default();
    let khac = cac.iter().take(12).map(|x| format!("- {}", x.as_str().unwrap_or(&x.to_string()).chars().take(300).collect::<String>())).collect::<Vec<_>>().join("\n");
    let prompt = format!(
        "# VĂN BẢN MẪU CỦA SỞ (tham khảo văn phong)\n{}\n\n\
# NGỮ CẢNH VĂN BẢN ĐANG SOẠN\nLoại: {} | Trích yếu: {} | Kính gửi: {}\nCác đoạn khác (để giữ mạch, KHÔNG sửa):\n{}\n\n\
# YÊU CẦU\n{yc}\n\n<doan_can_sua>\n{text}\n</doan_can_sua>\n\n\
Chỉ trả về JSON: {{\"text\": \"đoạn đã sửa (nhiều đoạn thì ngăn bằng \\n)\", \"giai_thich\": \"1 câu ngắn nêu đã sửa gì\"}}.\n\
Giữ tiền tố cú pháp nếu có (\"## \", \"> \"), giữ **đậm**/*nghiêng*.",
        vi_du(&chon_vi_du(dd, loai, text, 1)?),
        ten_loai(loai),
        nc.get("trich_yeu").and_then(|x| x.as_str()).unwrap_or(""),
        nc.get("kinh_gui").map(|x| x.to_string()).unwrap_or_default(),
        khac
    );
    let kq = lay_json(&goi_claude(&he_thong(dd, hs), &prompt)?)?;
    Ok(json!({
        "text": kq.get("text").and_then(|x| x.as_str()).unwrap_or("").trim(),
        "giai_thich": kq.get("giai_thich").cloned().unwrap_or(json!("")),
    }))
}

/// Rà văn phong cả văn bản.
pub fn ra_soat(dd: &DuongDan, hs: &HoSoCoQuan, spec: &Value) -> Result<Value, LoiAi> {
    let loai = spec.get("loai").and_then(|x| x.as_str()).unwrap_or("cong_van");
    let gon = json!({
        "loai": spec.get("loai"),
        "trich_yeu": spec.get("trich_yeu"),
        "kinh_gui": spec.get("kinh_gui"),
        "can_cu": spec.get("can_cu"),
        "noi_dung": spec.get("noi_dung"),
        "noi_nhan": spec.get("noi_nhan"),
        "ky": spec.get("ky"),
        "phu_luc": spec.get("phu_luc"),
    });
    let prompt = format!(
        "# VĂN BẢN MẪU CỦA SỞ\n{}\n\n\
# VĂN BẢN CẦN RÀ SOÁT (dạng JSON; \"noi_dung\" là danh sách đoạn, đánh số từ 1; \"phu_luc\" là các phụ lục, khi nêu vấn đề ở đó thì \"doan\" là null)\n{}\n\n\
# NHIỆM VỤ\nRà soát văn phong, câu chữ, logic, căn cứ, chính tả, cách viết hoa, ngày tháng, sự thống nhất so với văn phong Sở và quy ước.\n\
Không rà lỗi trình bày (font, lề) vì máy đã lo. Chỉ nêu vấn đề thật, tối đa 12 mục, quan trọng trước.\n\
Chỉ trả về JSON: {{\"danh_gia\": \"1-2 câu nhận xét chung\", \"van_de\": [{{\"vi_tri\": \"Đoạn 2 / Trích yếu / Nơi nhận…\",\n\
\"doan\": số thứ tự đoạn hoặc null, \"van_de\": \"…\", \"de_xuat\": \"câu/cụm từ thay thế cụ thể\"}}]}}",
        vi_du(&chon_vi_du(dd, loai, spec.get("trich_yeu").and_then(|x| x.as_str()).unwrap_or(""), 1)?),
        serde_json::to_string_pretty(&gon)?
    );
    lay_json(&goi_claude(&he_thong(dd, hs), &prompt)?)
}

/// Ghi thêm một dòng quy ước văn phong.
pub fn ghi_quy_uoc(dd: &DuongDan, dong: &str) -> Result<(), LoiAi> {
    let dong = dong.trim().trim_start_matches(['-', '•', ' ']).trim();
    if dong.is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(&dd.kho)?;
    let noi = std::fs::read_to_string(&dd.quy_uoc).unwrap_or_default();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&dd.quy_uoc)?;
    if !noi.is_empty() && !noi.ends_with('\n') {
        writeln!(f)?;
    }
    writeln!(f, "- {dong}")?;
    Ok(())
}
