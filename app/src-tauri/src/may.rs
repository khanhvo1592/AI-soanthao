//! Xử lý các yêu cầu giao diện (trước đây là API HTTP của server.py).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde_json::{json, Value};

use vanban_ai::DuongDan;
use vanban_core::{HoSoCoQuan, Spec, VanBanDay};

const PHIEN_BAN: &str = "2.0.0";

pub struct May {
    dd: DuongDan,
    xem: PathBuf,
    /// Giữ khi dùng thư mục xem trước; kèm ảnh trang của lần dựng gần nhất.
    ban_xem: Mutex<Option<BanXem>>,
    /// Giữ khi đọc, ghi file dữ liệu, để các lệnh chạy song song không ghi chồng nhau.
    du_lieu: Mutex<()>,
}

/// Lần dựng bằng Word gần nhất: nội dung .docx không đổi thì dùng lại ảnh, khỏi gọi Word.
struct BanXem {
    docx: Vec<u8>,
    trang: Vec<String>,
}

fn giu<T>(khoa: &Mutex<T>) -> MutexGuard<'_, T> {
    khoa.lock().unwrap_or_else(|e| e.into_inner())
}

impl May {
    pub fn moi() -> Result<Self, String> {
        let dong_goi = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("tai-nguyen").exists()))
            .unwrap_or(false);
        let dd = DuongDan::moi(dong_goi);
        dd.khoi_tao().map_err(|e| e.to_string())?;
        let xem = std::env::temp_dir().join("soan_van_ban_xem_truoc");
        std::fs::create_dir_all(&xem).map_err(|e| e.to_string())?;
        Ok(Self { dd, xem, ban_xem: Mutex::new(None), du_lieu: Mutex::new(()) })
    }

    pub fn goi(&self, url: &str, body: Option<Value>) -> Result<Value, String> {
        let (path, query) = tach_url(url);
        let body = body.unwrap_or(Value::Null);
        // Lệnh chờ lâu (Word, AI, hộp thoại) không giữ khóa dữ liệu, để vẫn lưu và mở được file
        let cho_lau = path.starts_with("/api/ai/")
            || matches!(path.as_str(), "/api/xem-word" | "/api/so-sanh" | "/api/chon-thu-muc" | "/api/kiem-tra" | "/api/ping");
        let _khoa = (!cho_lau).then(|| giu(&self.du_lieu));
        match path.as_str() {
            "/api/ping" => Ok(json!({"app": "SoanThaoVanBan", "phien_ban": PHIEN_BAN})),
            "/api/cau-hinh" if body.is_null() => self.doc_cau_hinh(),
            "/api/cau-hinh" => self.ghi_cau_hinh(&body),
            "/api/danh-sach" => self.danh_sach(),
            "/api/mo" => self.mo(query.get("path").map(String::as_str).unwrap_or("")),
            "/api/kho" => self.kho(),
            "/api/luu" => self.luu(&body),
            "/api/xuat" => self.xuat(&body),
            "/api/xem-word" => self.xem_word(&body),
            "/api/kiem-tra" => self.kiem_tra(&body),
            "/api/mo-word" => self.mo_word(&body),
            "/api/mo-thu-muc" => self.mo_thu_muc(),
            "/api/du-lieu" => self.dat_du_lieu(&body),
            "/api/chon-thu-muc" => self.chon_thu_muc(),
            "/api/ai/soan" => self.ai_soan(&body),
            "/api/ai/sua" => self.ai_sua(&body),
            "/api/ai/ra-soat" => self.ai_ra_soat(&body),
            "/api/kho/quy-uoc" => self.ghi_quy_uoc(&body),
            "/api/kho/ghi-nho" => self.ghi_nho(&body),
            "/api/kho/them-mau" => self.them_mau(&body),
            "/api/kho/luu-lam-mau" => self.luu_lam_mau(&body),
            "/api/so-sanh" => self.so_sanh(&body),
            _ => Err("Không có".into()),
        }
    }

    fn ho_so(&self) -> Result<HoSoCoQuan, String> {
        HoSoCoQuan::doc_file(&self.dd.cau_hinh).map_err(|e| e.to_string())
    }

    fn doc_cau_hinh(&self) -> Result<Value, String> {
        Ok(json!({
            "cau_hinh": self.ho_so()?,
            "du_lieu": self.dd.du_lieu,
            "van_ban": self.dd.van_ban,
            "du_lieu_mac_dinh": self.dd.thu_muc_mac_dinh(),
            "phien_ban": PHIEN_BAN,
            "dong_goi": self.dd.dong_goi,
        }))
    }

    fn ghi_cau_hinh(&self, body: &Value) -> Result<Value, String> {
        let gui = body.get("cau_hinh").cloned().unwrap_or(json!({}));
        let hs = if gui.as_object().is_some_and(|o| o.is_empty()) {
            HoSoCoQuan::mau()
        } else {
            self.ho_so()?.cap_nhat_tu_json(&gui.to_string()).map_err(|e| e.to_string())?
        };
        hs.ghi_file(&self.dd.cau_hinh).map_err(|e| e.to_string())?;
        Ok(json!({ "cau_hinh": hs }))
    }

    fn danh_sach(&self) -> Result<Value, String> {
        let mut van_ban = liet_ke(&self.dd.van_ban, "json");
        van_ban.sort_by_key(|p| std::cmp::Reverse(std::fs::metadata(p).and_then(|m| m.modified()).ok()));
        let mau = liet_ke(&self.dd.vi_du, "json");
        let mut docx = liet_ke(&self.dd.van_ban, "docx");
        docx.extend(liet_ke(&self.dd.van_ban, "doc"));
        docx.sort();
        Ok(json!({
            "thu_muc": self.dd.van_ban,
            "van_ban": van_ban.iter().filter_map(|p| p.file_name().map(|s| s.to_string_lossy().into_owned())).collect::<Vec<_>>(),
            "docx": docx.iter().filter_map(|p| p.file_name().map(|s| s.to_string_lossy().into_owned())).collect::<Vec<_>>(),
            "mau": mau,
        }))
    }

    fn so_sanh(&self, body: &Value) -> Result<Value, String> {
        let _khoa = giu(&self.ban_xem);
        let p_phai = self.duong_an_toan(body.get("path").and_then(|x| x.as_str()).or_else(|| body.get("phai").and_then(|x| x.as_str())).unwrap_or(""), true)?;
        let phai_la_word = la_word(&p_phai);
        let (dong_trai, ten_trai) = if let Some(spec) = body.get("spec") {
            let ten = body.get("ten_trai").and_then(|x| x.as_str()).unwrap_or("Văn bản đang soạn").to_string();
            if phai_la_word {
                let tam = self.xem.join("so_sanh_hien_tai.docx");
                let hs = self.ho_so()?;
                let vb = VanBanDay::tu_spec(Spec::tu_json(&spec.to_string()).map_err(|e| e.to_string())?, &hs).map_err(|e| e.to_string())?;
                vanban_docx::ghi_file(&vb, &tam).map_err(|e| e.to_string())?;
                (vanban_kiemtra::dong_tu_docx(&tam).map_err(|e| e.to_string())?, ten)
            } else {
                let spec = Spec::tu_json(&spec.to_string()).map_err(|e| e.to_string())?;
                (vanban_kiemtra::dong_tu_spec(&spec), ten)
            }
        } else {
            let p = self.duong_an_toan(body.get("trai").and_then(|x| x.as_str()).unwrap_or(""), true)?;
            if la_json(&p) != la_json(&p_phai) {
                let trai_docx = self.json_sang_docx_tam(&p, "so_sanh_trai.docx")?;
                let phai_docx = self.json_sang_docx_tam(&p_phai, "so_sanh_phai.docx")?;
                let dong_trai = self.doc_dong_so_sanh(&trai_docx)?;
                let dong_phai = self.doc_dong_so_sanh(&phai_docx)?;
                let kq = vanban_kiemtra::so_sanh(&dong_trai, &dong_phai, &ten_file(&p), &ten_file(&p_phai));
                return serde_json::to_value(kq).map_err(|e| e.to_string());
            }
            (self.doc_dong_so_sanh(&p)?, ten_file(&p))
        };
        let dong_phai = self.doc_dong_so_sanh(&p_phai)?;
        let kq = vanban_kiemtra::so_sanh(&dong_trai, &dong_phai, &ten_trai, &ten_file(&p_phai));
        serde_json::to_value(kq).map_err(|e| e.to_string())
    }

    fn json_sang_docx_tam(&self, duong_dan: &Path, ten: &str) -> Result<PathBuf, String> {
        if !la_json(duong_dan) {
            return Ok(duong_dan.to_path_buf());
        }
        let spec = Spec::doc_file(duong_dan).map_err(|e| e.to_string())?;
        let hs = self.ho_so()?;
        let vb = VanBanDay::tu_spec(spec, &hs).map_err(|e| e.to_string())?;
        let ra = self.xem.join(ten);
        vanban_docx::ghi_file(&vb, &ra).map_err(|e| e.to_string())?;
        Ok(ra)
    }

    fn doc_dong_so_sanh(&self, duong_dan: &Path) -> Result<Vec<vanban_kiemtra::DongVanBan>, String> {
        let duoi = duong_dan.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        if duoi == "doc" {
            let docx = vanban_word::sang_docx(duong_dan).map_err(|e| e.to_string())?;
            return vanban_kiemtra::dong_tu_docx(&docx).map_err(|e| e.to_string());
        }
        vanban_kiemtra::dong_tu_file(duong_dan)
    }

    fn duong_an_toan(&self, p: &str, phai_co: bool) -> Result<PathBuf, String> {
        let full = if Path::new(p).is_absolute() { PathBuf::from(p) } else { self.dd.van_ban.join(p) };
        let full = chuan_hoa(&full);
        let vb = chuan_hoa(&self.dd.van_ban);
        let mau = chuan_hoa(&self.dd.vi_du);
        if !full.starts_with(&vb) && !full.starts_with(&mau) {
            return Err("Đường dẫn ngoài thư mục cho phép".into());
        }
        if phai_co && !full.exists() {
            return Err("Không tìm thấy file".into());
        }
        Ok(full)
    }

    fn mo(&self, path: &str) -> Result<Value, String> {
        let p = self.duong_an_toan(path, true)?;
        let spec: Value = serde_json::from_str(&std::fs::read_to_string(&p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        Ok(json!({ "path": p, "spec": spec }))
    }

    fn kho(&self) -> Result<Value, String> {
        let mut ds = Vec::new();
        if self.dd.chi_muc.exists() {
            if let Ok(v) = serde_json::from_str::<Vec<Value>>(&std::fs::read_to_string(&self.dd.chi_muc).unwrap_or_default()) {
                ds = v
                    .into_iter()
                    .map(|o| json!({"file": o.get("file"), "loai": o.get("loai"), "trich_yeu": o.get("trich_yeu")}))
                    .collect();
            }
        }
        Ok(json!({
            "mau": ds,
            "thu_muc_mau": self.dd.mau,
            "quy_uoc": std::fs::read_to_string(&self.dd.quy_uoc).unwrap_or_default(),
        }))
    }

    fn luu(&self, body: &Value) -> Result<Value, String> {
        let path = body.get("path").and_then(|x| x.as_str()).unwrap_or("");
        let p = self.duong_an_toan(path, false)?;
        let mau = chuan_hoa(&self.dd.vi_du);
        if p.starts_with(&mau) {
            return Err("Không ghi đè file mẫu — hãy 'Lưu thành' tên mới".into());
        }
        let spec = body.get("spec").cloned().unwrap_or(json!({}));
        std::fs::write(&p, serde_json::to_string_pretty(&spec).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
        Ok(json!({ "path": p }))
    }

    fn dung_docx(&self, spec: &Value, json_path: &Path) -> Result<PathBuf, String> {
        let hs = self.ho_so()?;
        let vb = VanBanDay::tu_spec(Spec::tu_json(&spec.to_string()).map_err(|e| e.to_string())?, &hs).map_err(|e| e.to_string())?;
        let mut out = json_path.with_extension("docx");
        if let Err(e) = vanban_docx::ghi_file(&vb, &out) {
            let ten = format!(
                "{} ({}).docx",
                json_path.file_stem().and_then(|s| s.to_str()).unwrap_or("van-ban"),
                chrono_gio()
            );
            out = json_path.with_file_name(ten);
            vanban_docx::ghi_file(&vb, &out).map_err(|e2| format!("{e}; {e2}"))?;
        }
        Ok(out)
    }

    fn ket_qua_kiem_tra(&self, docx: &Path) -> Result<Value, String> {
        let kq = vanban_kiemtra::kiem_tra_file(docx).map_err(|e| e.to_string())?;
        let dong: Vec<String> = kq.dong().into_iter().filter(|l| l.starts_with('[')).collect();
        Ok(json!({ "so_loi": kq.so_loi(), "dong": dong }))
    }

    fn xuat(&self, body: &Value) -> Result<Value, String> {
        let path = body.get("path").and_then(|x| x.as_str()).unwrap_or("");
        let p = self.duong_an_toan(path, false)?;
        let mau = chuan_hoa(&self.dd.vi_du);
        if p.starts_with(&mau) {
            return Err("Hãy 'Lưu thành' tên mới trước khi xuất".into());
        }
        let spec = body.get("spec").cloned().unwrap_or(json!({}));
        std::fs::write(&p, serde_json::to_string_pretty(&spec).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
        let docx = self.dung_docx(&spec, &p)?;
        Ok(json!({ "docx": docx, "kiem_tra": self.ket_qua_kiem_tra(&docx)? }))
    }

    fn dung_van_ban(&self, body: &Value) -> Result<VanBanDay, String> {
        let spec = body.get("spec").cloned().unwrap_or(json!({}));
        let spec = Spec::tu_json(&spec.to_string()).map_err(|e| e.to_string())?;
        VanBanDay::tu_spec(spec, &self.ho_so()?).map_err(|e| e.to_string())
    }

    /// Rà thể thức bản đang soạn; không cần tới Word.
    fn kiem_tra(&self, body: &Value) -> Result<Value, String> {
        static SO: AtomicU64 = AtomicU64::new(0);
        let vb = self.dung_van_ban(body)?;
        let docx = std::env::temp_dir().join(format!("soan_van_ban_kiem_tra_{}_{}.docx", std::process::id(), SO.fetch_add(1, Ordering::Relaxed)));
        vanban_docx::ghi_file(&vb, &docx).map_err(|e| e.to_string())?;
        let kq = self.ket_qua_kiem_tra(&docx);
        let _ = std::fs::remove_file(&docx);
        Ok(json!({ "kiem_tra": kq? }))
    }

    fn xem_word(&self, body: &Value) -> Result<Value, String> {
        let vb = self.dung_van_ban(body)?;
        let noi_dung = vanban_docx::tao_docx(&vb).map_err(|e| e.to_string())?;
        let mut ban_xem = giu(&self.ban_xem);
        if let Some(b) = ban_xem.as_ref().filter(|b| b.docx == noi_dung) {
            return Ok(json!({ "trang": b.trang }));
        }
        if let Ok(rd) = std::fs::read_dir(&self.xem) {
            for e in rd.flatten() {
                let _ = std::fs::remove_file(e.path());
            }
        }
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let docx = self.xem.join(format!("xem_{stamp}.docx"));
        std::fs::write(&docx, &noi_dung).map_err(|e| e.to_string())?;
        let kq = vanban_word::xem_truoc(&docx, &self.xem, 110).map_err(|e| e.to_string())?;
        let mut trang = Vec::new();
        for p in kq.trang {
            let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
            trang.push(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)));
        }
        let kq = json!({ "trang": trang });
        *ban_xem = Some(BanXem { docx: noi_dung, trang });
        Ok(kq)
    }

    fn mo_word(&self, body: &Value) -> Result<Value, String> {
        let p = PathBuf::from(body.get("docx").and_then(|x| x.as_str()).unwrap_or(""));
        let p = chuan_hoa(&p);
        let vb = chuan_hoa(&self.dd.van_ban);
        if !p.starts_with(&vb) {
            return Err("Đường dẫn không hợp lệ".into());
        }
        vanban_word::mo_bang_he_thong(&p).map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    fn mo_thu_muc(&self) -> Result<Value, String> {
        vanban_word::mo_bang_he_thong(&self.dd.van_ban).map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    fn dat_du_lieu(&self, body: &Value) -> Result<Value, String> {
        let p = PathBuf::from(body.get("path").and_then(|x| x.as_str()).unwrap_or("").trim());
        std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
        DuongDan::dat_thu_muc_du_lieu(&p).map_err(|e| e.to_string())?;
        let can = p != self.dd.du_lieu;
        Ok(json!({ "ok": true, "can_khoi_dong_lai": can }))
    }

    fn chon_thu_muc(&self) -> Result<Value, String> {
        let path = vanban_word::chon_thu_muc("Chọn thư mục dữ liệu").map_err(|e| e.to_string())?;
        Ok(json!({ "path": path }))
    }

    fn ai_soan(&self, body: &Value) -> Result<Value, String> {
        let hs = self.ho_so()?;
        vanban_ai::soan(
            &self.dd,
            &hs,
            body.get("loai").and_then(|x| x.as_str()).unwrap_or("cong_van"),
            body.get("yeu_cau").and_then(|x| x.as_str()).unwrap_or(""),
            body.get("tai_lieu").and_then(|x| x.as_str()).unwrap_or(""),
            body.get("spec"),
        )
        .map_err(|e| e.to_string())
    }

    fn ai_sua(&self, body: &Value) -> Result<Value, String> {
        let hs = self.ho_so()?;
        vanban_ai::sua_doan(
            &self.dd,
            &hs,
            body.get("text").and_then(|x| x.as_str()).unwrap_or(""),
            body.get("tac_vu").and_then(|x| x.as_str()).unwrap_or("van_phong"),
            body.get("yeu_cau").and_then(|x| x.as_str()).unwrap_or(""),
            body.get("ngu_canh"),
        )
        .map_err(|e| e.to_string())
    }

    fn ai_ra_soat(&self, body: &Value) -> Result<Value, String> {
        let hs = self.ho_so()?;
        let spec = body.get("spec").cloned().unwrap_or(json!({}));
        vanban_ai::ra_soat(&self.dd, &hs, &spec).map_err(|e| e.to_string())
    }

    fn ghi_quy_uoc(&self, body: &Value) -> Result<Value, String> {
        std::fs::create_dir_all(&self.dd.kho).map_err(|e| e.to_string())?;
        std::fs::write(&self.dd.quy_uoc, body.get("text").and_then(|x| x.as_str()).unwrap_or("")).map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    fn ghi_nho(&self, body: &Value) -> Result<Value, String> {
        vanban_ai::ghi_quy_uoc(&self.dd, body.get("dong").and_then(|x| x.as_str()).unwrap_or("")).map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    fn them_mau(&self, body: &Value) -> Result<Value, String> {
        let ten = Path::new(body.get("ten").and_then(|x| x.as_str()).unwrap_or(""))
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let thap = ten.to_lowercase();
        if !(thap.ends_with(".docx") || thap.ends_with(".doc")) {
            return Err("Chỉ nhận file .docx hoặc .doc".into());
        }
        std::fs::create_dir_all(&self.dd.mau).map_err(|e| e.to_string())?;
        let data = body.get("data").and_then(|x| x.as_str()).unwrap_or("");
        let bytes = base64::engine::general_purpose::STANDARD.decode(data).map_err(|e| e.to_string())?;
        std::fs::write(self.dd.mau.join(&ten), bytes).map_err(|e| e.to_string())?;
        let ds = vanban_ai::hoc(&self.dd, None).map_err(|e| e.to_string())?;
        Ok(json!({ "so_mau": ds.len() }))
    }

    fn luu_lam_mau(&self, body: &Value) -> Result<Value, String> {
        let p = PathBuf::from(body.get("docx").and_then(|x| x.as_str()).unwrap_or(""));
        let p = chuan_hoa(&p);
        let vb = chuan_hoa(&self.dd.van_ban);
        if !p.starts_with(&vb) {
            return Err("Đường dẫn không hợp lệ".into());
        }
        std::fs::create_dir_all(&self.dd.mau).map_err(|e| e.to_string())?;
        let ten = format!("VB_{}", p.file_name().and_then(|s| s.to_str()).unwrap_or("mau.docx"));
        std::fs::copy(&p, self.dd.mau.join(ten)).map_err(|e| e.to_string())?;
        let ds = vanban_ai::hoc(&self.dd, None).map_err(|e| e.to_string())?;
        Ok(json!({ "so_mau": ds.len() }))
    }
}

/// Đường dẫn tuyệt đối đã chuẩn hóa, bỏ tiền tố `\\?\` của Windows.
/// File chưa tồn tại (lưu tên mới) thì chuẩn hóa thư mục chứa nó.
fn chuan_hoa(p: &Path) -> PathBuf {
    let full = std::fs::canonicalize(p).ok().or_else(|| {
        let ten = p.file_name()?;
        Some(std::fs::canonicalize(p.parent()?).ok()?.join(ten))
    });
    let Some(full) = full else { return p.to_path_buf() };
    let chu = full.to_string_lossy();
    if let Some(mang) = chu.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{mang}"))
    } else if let Some(o_dia) = chu.strip_prefix(r"\\?\") {
        PathBuf::from(o_dia)
    } else {
        full
    }
}

fn ten_file(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
}

fn la_word(p: &Path) -> bool {
    p.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case("docx") || x.eq_ignore_ascii_case("doc"))
}

fn la_json(p: &Path) -> bool {
    p.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case("json"))
}

fn liet_ke(thu_muc: &Path, duoi: &str) -> Vec<PathBuf> {
    let mut ds = Vec::new();
    if let Ok(rd) = std::fs::read_dir(thu_muc) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case(duoi)) {
                ds.push(p);
            }
        }
    }
    ds.sort();
    ds
}

fn tach_url(url: &str) -> (String, std::collections::HashMap<String, String>) {
    let (path, q) = url.split_once('?').unwrap_or((url, ""));
    let mut map = std::collections::HashMap::new();
    for cap in q.split('&').filter(|s| !s.is_empty()) {
        let (k, v) = cap.split_once('=').unwrap_or((cap, ""));
        map.insert(k.to_string(), giai_ma(v));
    }
    (path.to_string(), map)
}

fn giai_ma(s: &str) -> String {
    let mut ra = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                if let Ok(v) = u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                    ra.push(v);
                    i += 3;
                    continue;
                }
                ra.push(b[i]);
                i += 1;
            }
            b'+' => {
                ra.push(b' ');
                i += 1;
            }
            c => {
                ra.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&ra).into_owned()
}

fn chrono_gio() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) + 7 * 3600;
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{h:02}{m:02}{s:02}")
}

#[cfg(test)]
mod kiem_thu {
    use super::*;

    fn may_tam(ten: &str) -> (May, PathBuf) {
        let goc = std::env::temp_dir().join(format!("soanthao-thu-{ten}-{}", std::process::id()));
        let vi_du = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.claude/skills/soan-van-ban-so");
        let dd = DuongDan::tu(vi_du, goc.clone(), false);
        dd.khoi_tao().unwrap();
        (May { dd, xem: goc.join("xem"), ban_xem: Mutex::new(None), du_lieu: Mutex::new(()) }, goc)
    }

    #[test]
    fn luu_va_xuat_van_ban_moi() {
        let (may, goc) = may_tam("luu-moi");
        let spec = json!({"loai": "cong_van", "nam": 2027, "trich_yeu": "V/v thử", "kinh_gui": ["Sở Y tỉnh X"], "noi_dung": ["Nội dung./."]});
        let r = may.goi("/api/luu", Some(json!({"path": "Văn bản mới.json", "spec": spec}))).unwrap();
        let p = r["path"].as_str().unwrap();
        assert!(Path::new(p).exists() && !p.starts_with(r"\\?\"), "{p}");
        let r = may.goi("/api/xuat", Some(json!({"path": "Bản xuất.json", "spec": spec}))).unwrap();
        assert!(Path::new(r["docx"].as_str().unwrap()).exists());
        let _ = std::fs::remove_dir_all(goc);
    }

    #[test]
    fn kiem_tra_khong_can_word_va_khong_bi_xem_truoc_chan() {
        let (may, goc) = may_tam("kiem-tra");
        let spec = json!({"loai": "cong_van", "nam": 2027, "trich_yeu": "V/v thử", "kinh_gui": ["Sở Y tỉnh X"], "noi_dung": ["Nội dung./."]});
        let _dang_xem = giu(&may.ban_xem); // như đang chờ Word
        let r = may.goi("/api/kiem-tra", Some(json!({"spec": spec}))).unwrap();
        assert_eq!(r["kiem_tra"]["so_loi"], 0, "{r}");
        assert!(may.goi("/api/luu", Some(json!({"path": "Thử.json", "spec": spec}))).is_ok());
        let _ = std::fs::remove_dir_all(goc);
    }

    #[test]
    fn chan_luu_ngoai_thu_muc() {
        let (may, goc) = may_tam("luu-ngoai");
        for p in ["../ngoai.json", "../khong-co/ngoai.json"] {
            assert!(may.goi("/api/luu", Some(json!({"path": p, "spec": {}}))).is_err(), "{p}");
        }
        assert!(!goc.join("ngoai.json").exists());
        let _ = std::fs::remove_dir_all(goc);
    }
}
