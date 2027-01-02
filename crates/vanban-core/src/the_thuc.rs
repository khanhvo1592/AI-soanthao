//! Quy tắc thể thức không phụ thuộc thư viện Word: chuyển (spec + hồ sơ cơ quan)
//! thành các chuỗi và dòng đã định dạng sẵn để bộ sinh .docx chỉ việc vẽ.
//!
//! Mỗi hàm ở đây tương ứng một hàm trong `tao_van_ban.py` và phải cho kết quả y hệt.

use std::sync::LazyLock;

use regex::Regex;

use crate::{HoSoCoQuan, Khoi, LoaiVanBan, Loi, NguoiKy, PhuLuc, Spec, TrinhBay};

/// Văn bản đã ghép spec với hồ sơ cơ quan: mọi trường đều có giá trị.
#[derive(Debug, Clone, PartialEq)]
pub struct VanBanDay {
    pub loai: LoaiVanBan,
    /// (tên loại in hoa, ký hiệu loại); `None` là công văn.
    pub ten_loai: Option<(String, String)>,
    pub co_quan_chu_quan: String,
    pub co_quan: Vec<String>,
    pub do_dai_gach_co_quan: f64,
    pub so_ky_hieu: String,
    pub dia_danh_ngay_thang: String,
    pub trich_yeu: String,
    pub kinh_gui: Vec<String>,
    pub tham_quyen: Vec<String>,
    pub can_cu: Vec<String>,
    pub noi_dung: Vec<Khoi>,
    pub noi_nhan: Vec<String>,
    pub ky: NguoiKy,
    pub phu_luc: Vec<PhuLuc>,
    /// Dòng "(Kèm theo …)" dùng chung cho các phụ lục.
    pub kem_theo: String,
    /// Tên cơ quan in hoa đầy đủ (phần đầu kết luận giám định).
    pub co_quan_kl: Vec<String>,
    /// Tiêu đề phần xác nhận của cơ quan (kết luận giám định).
    pub tieu_de_xac_nhan: Vec<String>,
    pub trinh_bay: TrinhBay,
    pub spec: Spec,
}

impl VanBanDay {
    /// Ghép spec với hồ sơ cơ quan (spec ghi rõ thì spec thắng).
    pub fn tu_spec(spec: Spec, ho_so: &HoSoCoQuan) -> Result<Self, Loi> {
        let ten_loai = ten_loai(&spec);
        let ky = spec.ky.clone().unwrap_or_default();
        Ok(Self {
            loai: spec.loai,
            co_quan_chu_quan: spec.co_quan_chu_quan.clone().unwrap_or_else(|| ho_so.co_quan_chu_quan.clone()),
            co_quan: spec.co_quan.clone().unwrap_or_else(|| ho_so.co_quan.clone()),
            do_dai_gach_co_quan: spec.khac.get("_do_dai_gach_cq").and_then(|v| v.as_f64()).unwrap_or(ho_so.do_dai_gach),
            so_ky_hieu: so_ky_hieu(&spec, ho_so, ten_loai.as_ref()),
            dia_danh_ngay_thang: dia_danh_ngay_thang(&spec, ho_so),
            trich_yeu: spec.trich_yeu.clone().unwrap_or_default(),
            kinh_gui: spec.kinh_gui.as_ref().map(|k| k.danh_sach()).unwrap_or_default(),
            tham_quyen: spec.tham_quyen.clone().unwrap_or_else(|| ho_so.tham_quyen()),
            can_cu: spec.can_cu.clone().unwrap_or_default(),
            noi_dung: spec.noi_dung.clone(),
            noi_nhan: noi_nhan(&spec),
            co_quan_kl: spec.co_quan_kl.clone().unwrap_or_else(|| ho_so.co_quan_kl.clone()),
            tieu_de_xac_nhan: spec.tieu_de_xac_nhan.clone().unwrap_or_else(|| ho_so.tieu_de_xac_nhan()),
            trinh_bay: spec.trinh_bay()?,
            phu_luc: spec.phu_luc.clone().unwrap_or_default(),
            kem_theo: kem_theo(&spec, ho_so, ten_loai.as_ref()),
            ten_loai,
            ky,
            spec,
        })
    }
}

/// Tên loại và ký hiệu loại; `ten_loai` tự nêu trong spec thắng loại có sẵn.
pub fn ten_loai(spec: &Spec) -> Option<(String, String)> {
    match spec.ten_loai.as_deref() {
        Some(t) if !t.is_empty() => Some((t.to_uppercase(), spec.ky_hieu_loai.clone().unwrap_or_default())),
        _ => spec.loai.ten_va_ky_hieu().map(|(t, k)| (t.to_string(), k.to_string())),
    }
}

/// "Số:          /QĐ-SVHTTDL" — để trống số cho văn thư cấp khi phát hành.
pub fn so_ky_hieu(spec: &Spec, ho_so: &HoSoCoQuan, ten_loai: Option<&(String, String)>) -> String {
    let skh = match spec.so_ky_hieu.as_deref() {
        Some(x) if !x.is_empty() => x.to_string(),
        _ => {
            let vt = spec.viet_tat_co_quan.as_deref().unwrap_or(&ho_so.viet_tat_co_quan);
            let don_vi = spec.don_vi_soan.as_deref().unwrap_or("");
            match ten_loai {
                Some((_, kh)) => {
                    let mut s = format!("{kh}-{vt}");
                    if spec.ky_hieu_kem_don_vi == Some(true) && !don_vi.is_empty() {
                        s.push('-');
                        s.push_str(don_vi);
                    }
                    s
                }
                None if don_vi.is_empty() => vt.to_string(),
                None => format!("{vt}-{don_vi}"),
            }
        }
    };
    match spec.so.as_deref() {
        Some(so) if !so.is_empty() => format!("Số: {so}/{skh}"),
        _ => format!("Số:          /{skh}"),
    }
}

static NGAY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{1,2})/(\d{1,2})/(\d{4})").unwrap());

/// Ngày < 10 thêm 0; tháng 1, 2 thêm 0 (NĐ 30, Phụ lục I).
fn ngay_hai_so(d: u32) -> String {
    if d < 10 { format!("{d:02}") } else { d.to_string() }
}
fn thang_nd30(m: u32) -> String {
    if m < 3 { format!("{m:02}") } else { m.to_string() }
}

/// "Cần Thơ, ngày 05 tháng 01 năm 2026" hoặc để trống ngày, tháng.
pub fn dia_danh_ngay_thang(spec: &Spec, ho_so: &HoSoCoQuan) -> String {
    let dd = spec.dia_danh.as_deref().unwrap_or(&ho_so.dia_danh);
    if let Some(n) = spec.ngay.as_ref().and_then(|v| v.as_str()) {
        if let Some(c) = NGAY.captures(n) {
            let so = |i: usize| c[i].parse::<u32>().unwrap_or(0);
            return format!("{dd}, ngày {} tháng {} năm {}", ngay_hai_so(so(1)), thang_nd30(so(2)), so(3));
        }
    }
    let nam = spec.nam.unwrap_or(2026);
    match spec.thang {
        Some(t) => format!("{dd}, ngày      tháng {} năm {nam}", thang_nd30(t)),
        None => format!("{dd}, ngày      tháng      năm {nam}"),
    }
}

/// Nơi nhận đã chuẩn hóa: bỏ "- " đầu dòng, dòng giữa kết thúc ";" (hoặc ":"), dòng cuối ".".
pub fn noi_nhan(spec: &Spec) -> Vec<String> {
    let goc = spec.noi_nhan.clone().unwrap_or_else(|| {
        vec!["Như trên;".into(), format!("Lưu: VT, {}.", spec.don_vi_soan.as_deref().unwrap_or(""))]
    });
    let n = goc.len();
    goc.into_iter()
        .enumerate()
        .map(|(i, x)| {
            let mut x = x.trim_start_matches(['-', ' ']).trim_end().to_string();
            if i + 1 < n && !x.ends_with([';', ':']) {
                x.push(';');
            }
            if i + 1 == n && !x.ends_with('.') {
                x = format!("{}.", x.trim_end_matches(';'));
            }
            x
        })
        .collect()
}

/// Chữ số La Mã (1 → "I").
pub fn so_la_ma(mut n: usize) -> String {
    const BAC: [(usize, &str); 9] =
        [(100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut s = String::new();
    for (gia_tri, chu) in BAC {
        while n >= gia_tri {
            s.push_str(chu);
            n -= gia_tri;
        }
    }
    s
}

/// "Phụ lục" nếu chỉ có một; từ hai phụ lục trở lên đánh số La Mã: "Phụ lục I", "Phụ lục II"…
pub fn nhan_phu_luc(thu_tu: usize, tong: usize) -> String {
    if tong > 1 { format!("Phụ lục {}", so_la_ma(thu_tu)) } else { "Phụ lục".into() }
}

/// "(Kèm theo Quyết định số 12/QĐ-SY ngày 05 tháng 01 năm 2027 của Sở Y tỉnh X)";
/// phần chưa có (số, ngày) để "…" cho văn thư điền.
pub fn kem_theo(spec: &Spec, ho_so: &HoSoCoQuan, ten_loai: Option<&(String, String)>) -> String {
    let ten = match ten_loai {
        None => "Công văn".to_string(),
        Some((t, _)) => {
            let thuong = t.to_lowercase();
            let mut c = thuong.chars();
            c.next().map(|d| d.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }
    };
    let so = if spec.loai.la_giam_dinh() {
        String::new()
    } else {
        let skh = so_ky_hieu(spec, ho_so, ten_loai);
        let skh = skh.trim_start_matches("Số:").trim();
        format!(" số {}{skh}", if skh.starts_with('/') { "…" } else { "" })
    };
    let dd = spec.dia_danh.as_deref().unwrap_or(&ho_so.dia_danh);
    let ngay = dia_danh_ngay_thang(spec, ho_so);
    let ngay = ngay.strip_prefix(dd).unwrap_or(&ngay).trim_start_matches([',', ' ']);
    let ngay = ngay.split_whitespace().collect::<Vec<_>>().join(" ");
    let ngay = ngay.replace("ngày tháng", "ngày … tháng").replace("tháng năm", "tháng … năm");
    let co_quan = match &spec.co_quan {
        Some(cq) if *cq != ho_so.co_quan => cq.join(" "),
        _ => ho_so.ten_day_du.clone(),
    };
    let cua = if co_quan.trim().is_empty() { String::new() } else { format!(" của {}", co_quan.trim()) };
    format!("(Kèm theo {ten}{so} {ngay}{cua})")
}

/// Kiểu một dòng trong `noi_dung` (cú pháp ghi trong SKILL.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dong<'a> {
    /// `# I. TIÊU ĐỀ` — đậm; `can_giua` khi là Chương/Mục/Phần.
    TieuDe1 { chu: &'a str, can_giua: bool },
    /// `## 1. Mục` — đậm.
    TieuDe2(&'a str),
    /// `### a) Tiểu mục` — đậm nghiêng.
    TieuDe3(&'a str),
    /// `> (Đính kèm …)` — căn giữa, nghiêng.
    GiuaNghieng(&'a str),
    /// `^ DÒNG` — căn giữa, đậm.
    GiuaDam(&'a str),
    /// `!! CÓ VI PHẠM.` — đậm, gạch chân.
    NhanManh(&'a str),
    /// `Điều 1. …` trong Quyết định: "Điều 1." in đậm, phần sau định dạng trong dòng.
    Dieu { so_dieu: &'a str, phan_sau: &'a str },
    /// Đoạn thường (kể cả gạch đầu dòng "- ").
    Thuong(&'a str),
}

static CHUONG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(Chương|Mục|PHẦN|Phần)\b").unwrap());
static DIEU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(Điều \d+\.)(.*)$").unwrap());

/// Phân loại một dòng; `None` với dòng trống (bị bỏ qua).
pub fn phan_loai_dong(dong: &str, loai: LoaiVanBan) -> Option<Dong<'_>> {
    let s = dong.trim_end();
    if s.is_empty() {
        return None;
    }
    Some(if let Some(x) = s.strip_prefix("### ") {
        Dong::TieuDe3(x)
    } else if let Some(x) = s.strip_prefix("## ") {
        Dong::TieuDe2(x)
    } else if let Some(x) = s.strip_prefix("# ") {
        Dong::TieuDe1 { chu: x, can_giua: CHUONG.is_match(x) }
    } else if let Some(x) = s.strip_prefix("> ") {
        Dong::GiuaNghieng(x)
    } else if let Some(x) = s.strip_prefix("!! ") {
        Dong::NhanManh(x)
    } else if let Some(x) = s.strip_prefix("^ ") {
        Dong::GiuaDam(x)
    } else if let (LoaiVanBan::QuyetDinh, Some(c)) = (loai, DIEU.captures(s)) {
        let (a, b) = (c.get(1).unwrap(), c.get(2).unwrap());
        Dong::Dieu { so_dieu: &s[a.range()], phan_sau: &s[b.range()] }
    } else {
        Dong::Thuong(s)
    })
}

/// Một đoạn chữ cùng định dạng trong dòng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoanChu<'a> {
    pub chu: &'a str,
    pub dam: bool,
    pub nghieng: bool,
}

static TRONG_DONG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*\*.+?\*\*\*|\*\*.+?\*\*|\*.+?\*").unwrap());

/// Tách `**đậm**`, `*nghiêng*`, `***đậm nghiêng***` (như `add_rich` của bản Python).
pub fn tach_dinh_dang(s: &str) -> Vec<DoanChu<'_>> {
    let mut kq = Vec::new();
    let mut cuoi = 0;
    fn thuong(x: &str) -> DoanChu<'_> {
        DoanChu { chu: x, dam: false, nghieng: false }
    }
    for m in TRONG_DONG.find_iter(s) {
        if m.start() > cuoi {
            kq.push(thuong(&s[cuoi..m.start()]));
        }
        let p = m.as_str();
        kq.push(if p.len() >= 6 && p.starts_with("***") && p.ends_with("***") {
            DoanChu { chu: &p[3..p.len() - 3], dam: true, nghieng: true }
        } else if p.len() >= 4 && p.starts_with("**") && p.ends_with("**") {
            DoanChu { chu: &p[2..p.len() - 2], dam: true, nghieng: false }
        } else {
            DoanChu { chu: &p[1..p.len() - 1], dam: false, nghieng: true }
        });
        cuoi = m.end();
    }
    if cuoi < s.len() {
        kq.push(thuong(&s[cuoi..]));
    }
    kq
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(json: &str) -> Spec {
        Spec::tu_json(json).unwrap()
    }

    #[test]
    fn so_ky_hieu_cac_truong_hop() {
        let hs = HoSoCoQuan::mau();
        let sk = |j: &str| {
            let s = spec(j);
            so_ky_hieu(&s, &hs, ten_loai(&s).as_ref())
        };
        assert_eq!(sk(r#"{"don_vi_soan":"VP"}"#), "Số:          /SY-VP");
        assert_eq!(sk(r#"{}"#), "Số:          /SY");
        assert_eq!(sk(r#"{"loai":"quyet_dinh","don_vi_soan":"VP"}"#), "Số:          /QĐ-SY");
        assert_eq!(sk(r#"{"loai":"to_trinh","don_vi_soan":"VP","ky_hieu_kem_don_vi":true}"#), "Số:          /TTr-SY-VP");
        assert_eq!(sk(r#"{"so":"12","so_ky_hieu":"SY-P1"}"#), "Số: 12/SY-P1");
        assert_eq!(sk(r#"{"ten_loai":"quy định","ky_hieu_loai":"QyĐ"}"#), "Số:          /QyĐ-SY");
    }

    #[test]
    fn phu_luc_danh_so_va_kem_theo() {
        let la_ma: Vec<_> = [1, 4, 9, 14, 40].into_iter().map(so_la_ma).collect();
        assert_eq!(la_ma, ["I", "IV", "IX", "XIV", "XL"]);
        assert_eq!(nhan_phu_luc(1, 1), "Phụ lục");
        assert_eq!(nhan_phu_luc(2, 3), "Phụ lục II");
        let hs = HoSoCoQuan::mau();
        let kt = |j: &str| {
            let s = spec(j);
            kem_theo(&s, &hs, ten_loai(&s).as_ref())
        };
        assert_eq!(
            kt(r#"{"loai":"ke_hoach","so":"12","ngay":"5/1/2027"}"#),
            "(Kèm theo Kế hoạch số 12/KH-SY ngày 05 tháng 01 năm 2027 của Sở Y tỉnh X)"
        );
        assert_eq!(
            kt(r#"{"don_vi_soan":"VP","nam":2027}"#),
            "(Kèm theo Công văn số …/SY-VP ngày … tháng … năm 2027 của Sở Y tỉnh X)"
        );
    }

    #[test]
    fn ngay_thang_nd30() {
        let hs = HoSoCoQuan::mau();
        let nt = |j: &str| dia_danh_ngay_thang(&spec(j), &hs);
        assert_eq!(nt(r#"{"ngay":"5/1/2026"}"#), "X, ngày 05 tháng 01 năm 2026");
        assert_eq!(nt(r#"{"ngay":"15/3/2027"}"#), "X, ngày 15 tháng 3 năm 2027");
        assert_eq!(nt(r#"{"ngay":"09/12/2026","dia_danh":"Cần Thơ"}"#), "Cần Thơ, ngày 09 tháng 12 năm 2026");
        assert_eq!(nt(r#"{"nam":2027}"#), "X, ngày      tháng      năm 2027");
        assert_eq!(nt(r#"{"thang":"2"}"#), "X, ngày      tháng 02 năm 2026");
        assert_eq!(nt(r#"{"ngay":"không hợp lệ","thang":12}"#), "X, ngày      tháng 12 năm 2026");
    }

    #[test]
    fn noi_nhan_chuan_hoa() {
        let s = spec(r#"{"noi_nhan":["- Như trên", "GĐ Sở (b/c)", "Lưu: VT, VP;"]}"#);
        assert_eq!(noi_nhan(&s), vec!["Như trên;", "GĐ Sở (b/c);", "Lưu: VT, VP."]);
        let s = spec(r#"{"don_vi_soan":"P1"}"#);
        assert_eq!(noi_nhan(&s), vec!["Như trên;", "Lưu: VT, P1."]);
    }

    #[test]
    fn phan_loai_cac_dong() {
        let qd = LoaiVanBan::QuyetDinh;
        assert_eq!(phan_loai_dong("   ", qd), None);
        assert_eq!(phan_loai_dong("# Chương I", qd), Some(Dong::TieuDe1 { chu: "Chương I", can_giua: true }));
        assert_eq!(phan_loai_dong("# I. MỤC TIÊU", qd), Some(Dong::TieuDe1 { chu: "I. MỤC TIÊU", can_giua: false }));
        assert_eq!(phan_loai_dong("## 1. Mục", qd), Some(Dong::TieuDe2("1. Mục")));
        assert_eq!(phan_loai_dong("### a) Nhỏ", qd), Some(Dong::TieuDe3("a) Nhỏ")));
        assert_eq!(phan_loai_dong("!! CÓ VI PHẠM.", qd), Some(Dong::NhanManh("CÓ VI PHẠM.")));
        assert_eq!(
            phan_loai_dong("Điều 2. Ông A có trách nhiệm:", qd),
            Some(Dong::Dieu { so_dieu: "Điều 2.", phan_sau: " Ông A có trách nhiệm:" })
        );
        assert_eq!(phan_loai_dong("Điều 2. x", LoaiVanBan::CongVan), Some(Dong::Thuong("Điều 2. x")));
    }

    #[test]
    fn dinh_dang_trong_dong() {
        let d = tach_dinh_dang("Gửi **trước ngày 25/12** và *ghi rõ* ***tên***.");
        let rut: Vec<_> = d.iter().map(|x| (x.chu, x.dam, x.nghieng)).collect();
        assert_eq!(
            rut,
            vec![
                ("Gửi ", false, false),
                ("trước ngày 25/12", true, false),
                (" và ", false, false),
                ("ghi rõ", false, true),
                (" ", false, false),
                ("tên", true, true),
                (".", false, false),
            ]
        );
    }

    #[test]
    fn ho_so_tham_quyen() {
        let hs = HoSoCoQuan::mau();
        assert_eq!(hs.tham_quyen(), vec!["GIÁM ĐỐC SỞ Y", "TỈNH X"]);
        assert_eq!(hs.tieu_de_xac_nhan(), vec!["XÁC NHẬN CỦA SỞ Y", "TỈNH X"]);
    }
}
