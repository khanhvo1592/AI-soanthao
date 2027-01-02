//! So sánh hai văn bản theo từng đoạn, rồi theo từng từ khi đoạn bị sửa.

use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use vanban_core::the_thuc::nhan_phu_luc;
use vanban_core::{Khoi, LoaiVanBan, Spec};

use crate::{doc_file, LoiKiemTra};

/// Một dòng nội dung đưa vào bộ so sánh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DongVanBan {
    pub nhan: String,
    pub chu: String,
}

/// Loại khác biệt giữa hai văn bản.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaiThayDoi {
    Giong,
    Them,
    Bot,
    Sua,
}

/// Một mảnh từ trong đoạn bị sửa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ManhTu {
    pub loai: LoaiThayDoi,
    pub chu: String,
}

/// Một mục kết quả: đoạn giống, thêm, bớt hoặc sửa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MucSoSanh {
    pub loai: LoaiThayDoi,
    pub nhan_trai: Option<String>,
    pub nhan_phai: Option<String>,
    pub trai: Option<String>,
    pub phai: Option<String>,
    pub tu: Vec<ManhTu>,
}

/// Kết quả so sánh hai văn bản.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KetQuaSoSanh {
    pub ten_trai: String,
    pub ten_phai: String,
    pub so_giong: usize,
    pub so_them: usize,
    pub so_bot: usize,
    pub so_sua: usize,
    pub muc: Vec<MucSoSanh>,
}

impl KetQuaSoSanh {
    pub fn co_khac(&self) -> bool {
        self.so_them + self.so_bot + self.so_sua > 0
    }

    /// In tóm tắt và các chỗ khác nhau ra stdout.
    pub fn in_ra(&self) {
        println!("=== SO SÁNH VĂN BẢN");
        println!("Trái: {}", self.ten_trai);
        println!("Phải: {}", self.ten_phai);
        println!(
            "--- {} giống, {} sửa, {} thêm, {} bớt",
            self.so_giong, self.so_sua, self.so_them, self.so_bot
        );
        if !self.co_khac() {
            println!("Hai văn bản giống nhau về nội dung.");
            return;
        }
        for m in &self.muc {
            match m.loai {
                LoaiThayDoi::Giong => {}
                LoaiThayDoi::Sua => {
                    println!("[SỬA] {}", m.nhan_phai.as_deref().or(m.nhan_trai.as_deref()).unwrap_or(""));
                    println!("  - {}", m.trai.as_deref().unwrap_or(""));
                    println!("  + {}", m.phai.as_deref().unwrap_or(""));
                }
                LoaiThayDoi::Them => {
                    println!("[THÊM] {}", m.nhan_phai.as_deref().unwrap_or(""));
                    println!("  + {}", m.phai.as_deref().unwrap_or(""));
                }
                LoaiThayDoi::Bot => {
                    println!("[BỚT] {}", m.nhan_trai.as_deref().unwrap_or(""));
                    println!("  - {}", m.trai.as_deref().unwrap_or(""));
                }
            }
        }
    }
}

/// Các dòng của một phần nội dung; `dau` là tiền tố nhãn ("Phụ lục I, ").
fn them_khoi(ds: &mut Vec<DongVanBan>, dau: &str, khoi: &[Khoi]) {
    let (mut so_nd, mut so_bang) = (0usize, 0usize);
    let nhan = |s: String| format!("{dau}{s}");
    for k in khoi {
        match k {
            Khoi::Dong(s) => {
                so_nd += 1;
                them(ds, &nhan(format!("Nội dung {so_nd}")), s);
            }
            Khoi::CanCu { can_cu } => {
                for (i, d) in can_cu.iter().enumerate() {
                    them(ds, &nhan(format!("Căn cứ nội dung {}", i + 1)), d);
                }
            }
            Khoi::Bang(b) => {
                so_bang += 1;
                if let Some(td) = b.tieu_de.as_deref() {
                    them(ds, &nhan(format!("Bảng {so_bang}")), td);
                }
                if b.ngang == Some(true) {
                    them(ds, &nhan(format!("Bảng {so_bang}, hướng giấy")), "Trang ngang");
                }
                for (h, hang) in b.bang.iter().enumerate() {
                    let chu = hang.iter().map(|o| o.0.as_str()).collect::<Vec<_>>().join(" | ");
                    them(ds, &nhan(format!("Bảng {so_bang}, hàng {}", h + 1)), &chu);
                }
            }
        }
    }
}

/// Tách spec JSON thành các dòng nội dung để so sánh.
pub fn dong_tu_spec(spec: &Spec) -> Vec<DongVanBan> {
    let mut ds = Vec::new();
    them(&mut ds, "Loại", ten_loai(spec.loai));
    if let Some(t) = spec.ten_loai.as_deref() {
        them(&mut ds, "Tên loại", t);
    }
    if let Some(k) = spec.ky_hieu_loai.as_deref() {
        them(&mut ds, "Ký hiệu loại", k);
    }
    if let Some(s) = spec.co_quan_chu_quan.as_deref() {
        them(&mut ds, "Cơ quan chủ quản", s);
    }
    if let Some(cq) = &spec.co_quan {
        for (i, d) in cq.iter().enumerate() {
            them(&mut ds, &format!("Cơ quan {}", i + 1), d);
        }
    }
    if let Some(s) = spec.viet_tat_co_quan.as_deref() {
        them(&mut ds, "Viết tắt cơ quan", s);
    }
    if let Some(s) = spec.dia_danh.as_deref() {
        them(&mut ds, "Địa danh", s);
    }
    if let Some(s) = spec.don_vi_soan.as_deref() {
        them(&mut ds, "Đơn vị soạn", s);
    }
    if let Some(s) = spec.so.as_deref() {
        them(&mut ds, "Số", s);
    }
    if let Some(s) = spec.so_ky_hieu.as_deref() {
        them(&mut ds, "Số ký hiệu", s);
    }
    if let Some(ngay) = chu_gia_tri(spec.ngay.as_ref()) {
        them(&mut ds, "Ngày", &ngay);
    }
    if let Some(n) = spec.nam {
        them(&mut ds, "Năm", &n.to_string());
    }
    if let Some(n) = spec.thang {
        them(&mut ds, "Tháng", &n.to_string());
    }
    if let Some(ty) = spec.trich_yeu.as_deref() {
        for (i, d) in ty.lines().enumerate() {
            let nhan = if i == 0 { "Trích yếu".to_string() } else { format!("Trích yếu {}", i + 1) };
            them(&mut ds, &nhan, d);
        }
    }
    if let Some(kg) = &spec.kinh_gui {
        for (i, d) in kg.danh_sach().iter().enumerate() {
            them(&mut ds, &format!("Kính gửi {}", i + 1), d);
        }
    }
    if let Some(cc) = &spec.can_cu {
        for (i, d) in cc.iter().enumerate() {
            them(&mut ds, &format!("Căn cứ {}", i + 1), d);
        }
    }
    if let Some(tq) = &spec.tham_quyen {
        for (i, d) in tq.iter().enumerate() {
            them(&mut ds, &format!("Thẩm quyền {}", i + 1), d);
        }
    }
    them_khoi(&mut ds, "", &spec.noi_dung);
    if let Some(k) = spec.ket.as_deref() {
        them(&mut ds, "Kết", k);
    }
    if let Some(nn) = &spec.noi_nhan {
        for (i, d) in nn.iter().enumerate() {
            them(&mut ds, &format!("Nơi nhận {}", i + 1), d);
        }
    }
    if let Some(ky) = &spec.ky {
        them(&mut ds, "Quyền hạn ký", &ky.quyen_han);
        them(&mut ds, "Chức vụ ký", &ky.chuc_vu);
        them(&mut ds, "Người ký", &ky.ho_ten);
    }
    let phu_luc = spec.phu_luc.as_deref().unwrap_or_default();
    for (i, pl) in phu_luc.iter().enumerate() {
        let nhan = nhan_phu_luc(i + 1, phu_luc.len());
        them(&mut ds, &nhan, &pl.ten.replace('\n', " "));
        if pl.ngang {
            them(&mut ds, &format!("{nhan}, hướng giấy"), "Trang ngang");
        }
        if let Some(k) = pl.kem_theo.as_deref() {
            them(&mut ds, &format!("{nhan}, kèm theo"), k);
        }
        them_khoi(&mut ds, &format!("{nhan}, "), &pl.noi_dung);
    }
    if let Some(cq) = &spec.co_quan_kl {
        for (i, d) in cq.iter().enumerate() {
            them(&mut ds, &format!("Cơ quan kết luận {}", i + 1), d);
        }
    }
    if let Some(s) = spec.so_qd_trung_cau.as_deref() {
        them(&mut ds, "Số QĐ trưng cầu", s);
    }
    if let Some(tv) = &spec.thanh_vien {
        for (i, d) in tv.iter().enumerate() {
            them(&mut ds, &format!("Thành viên {}", i + 1), d);
        }
    }
    if let Some(s) = spec.xac_nhan.as_deref() {
        them(&mut ds, "Xác nhận", s);
    }
    if let Some(td) = &spec.tieu_de_phu {
        for (i, d) in td.danh_sach().iter().enumerate() {
            them(&mut ds, &format!("Tiêu đề phụ {}", i + 1), d);
        }
    }
    if let Some(s) = spec.tieu_de_ky.as_deref() {
        them(&mut ds, "Tiêu đề ký", s);
    }
    if let Some(s) = spec.hinh_thuc_giam_dinh.as_deref() {
        them(&mut ds, "Hình thức giám định", s);
    }
    if let Some(s) = spec.ten_van_ban.as_deref() {
        them(&mut ds, "Tên văn bản", s);
    }
    if let Some(v) = &spec.nguoi_giup_viec {
        if !v.is_null() {
            them(&mut ds, "Người giúp việc", &v.to_string());
        }
    }
    ds
}

/// Đọc file .docx và lấy các đoạn theo thứ tự tài liệu.
pub fn dong_tu_docx(duong_dan: &Path) -> Result<Vec<DongVanBan>, LoiKiemTra> {
    let tl = doc_file(duong_dan)?;
    let mut ds = Vec::new();
    let mut i = 0usize;
    for d in &tl.thu_tu {
        if d.chu.trim().is_empty() {
            continue;
        }
        i += 1;
        ds.push(DongVanBan { nhan: format!("Đoạn {i}"), chu: d.chu.trim().to_string() });
    }
    Ok(ds)
}

/// Đọc file .json (spec) hoặc .docx thành các dòng so sánh.
pub fn dong_tu_file(duong_dan: &Path) -> Result<Vec<DongVanBan>, String> {
    let duoi = duong_dan
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match duoi.as_str() {
        "json" => {
            let spec = Spec::doc_file(duong_dan).map_err(|e| e.to_string())?;
            Ok(dong_tu_spec(&spec))
        }
        "docx" => dong_tu_docx(duong_dan).map_err(|e| e.to_string()),
        _ => Err(format!("Chỉ so sánh được file .json hoặc .docx: {}", duong_dan.display())),
    }
}

/// So sánh hai danh sách dòng. Đoạn bớt rồi thêm liền nhau được gộp thành sửa khi đủ giống.
pub fn so_sanh(trai: &[DongVanBan], phai: &[DongVanBan], ten_trai: &str, ten_phai: &str) -> KetQuaSoSanh {
    let khoa_t: Vec<String> = trai.iter().map(|d| chuan_hoa(&d.chu)).collect();
    let khoa_p: Vec<String> = phai.iter().map(|d| chuan_hoa(&d.chu)).collect();
    let cap = lcs_cap(&khoa_t, &khoa_p);
    let mut muc = Vec::new();
    for (it, ip) in cap {
        match (it, ip) {
            (Some(i), Some(j)) => muc.push(MucSoSanh {
                loai: LoaiThayDoi::Giong,
                nhan_trai: Some(trai[i].nhan.clone()),
                nhan_phai: Some(phai[j].nhan.clone()),
                trai: Some(trai[i].chu.clone()),
                phai: Some(phai[j].chu.clone()),
                tu: Vec::new(),
            }),
            (Some(i), None) => muc.push(MucSoSanh {
                loai: LoaiThayDoi::Bot,
                nhan_trai: Some(trai[i].nhan.clone()),
                nhan_phai: None,
                trai: Some(trai[i].chu.clone()),
                phai: None,
                tu: Vec::new(),
            }),
            (None, Some(j)) => muc.push(MucSoSanh {
                loai: LoaiThayDoi::Them,
                nhan_trai: None,
                nhan_phai: Some(phai[j].nhan.clone()),
                trai: None,
                phai: Some(phai[j].chu.clone()),
                tu: Vec::new(),
            }),
            (None, None) => {}
        }
    }
    let muc = gop_sua(muc);
    let mut so_giong = 0;
    let mut so_them = 0;
    let mut so_bot = 0;
    let mut so_sua = 0;
    for m in &muc {
        match m.loai {
            LoaiThayDoi::Giong => so_giong += 1,
            LoaiThayDoi::Them => so_them += 1,
            LoaiThayDoi::Bot => so_bot += 1,
            LoaiThayDoi::Sua => so_sua += 1,
        }
    }
    KetQuaSoSanh {
        ten_trai: ten_trai.to_string(),
        ten_phai: ten_phai.to_string(),
        so_giong,
        so_them,
        so_bot,
        so_sua,
        muc: muc.into_iter().filter(|m| m.loai != LoaiThayDoi::Giong).collect(),
    }
}

fn them(ds: &mut Vec<DongVanBan>, nhan: &str, chu: &str) {
    let chu = chu.trim();
    if !chu.is_empty() {
        ds.push(DongVanBan { nhan: nhan.to_string(), chu: chu.to_string() });
    }
}

fn ten_loai(loai: LoaiVanBan) -> &'static str {
    match loai {
        LoaiVanBan::CongVan => "Công văn",
        LoaiVanBan::QuyetDinh => "Quyết định",
        LoaiVanBan::ToTrinh => "Tờ trình",
        LoaiVanBan::KeHoach => "Kế hoạch",
        LoaiVanBan::BaoCao => "Báo cáo",
        LoaiVanBan::ThongBao => "Thông báo",
        LoaiVanBan::GiayMoi => "Giấy mời",
        LoaiVanBan::HuongDan => "Hướng dẫn",
        LoaiVanBan::BienBan => "Biên bản",
        LoaiVanBan::ChuongTrinh => "Chương trình",
        LoaiVanBan::PhuongAn => "Phương án",
        LoaiVanBan::DeAn => "Đề án",
        LoaiVanBan::QuyChe => "Quy chế",
        LoaiVanBan::KetLuanGiamDinh => "Kết luận giám định",
        LoaiVanBan::GhiNhanGiamDinh => "Ghi nhận giám định",
    }
}

fn chu_gia_tri(v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

fn chuan_hoa(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tach_tu(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_string).collect()
}

fn lcs_cap(a: &[String], b: &[String]) -> Vec<(Option<usize>, Option<usize>)> {
    let n = a.len();
    let m = b.len();
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in 0..n {
        for j in 0..m {
            dp[i + 1][j + 1] = if a[i] == b[j] { dp[i][j] + 1 } else { dp[i + 1][j].max(dp[i][j + 1]) };
        }
    }
    let mut i = n;
    let mut j = m;
    let mut ra = Vec::new();
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && a[i - 1] == b[j - 1] {
            ra.push((Some(i - 1), Some(j - 1)));
            i -= 1;
            j -= 1;
        } else if j > 0 && (i == 0 || dp[i][j - 1] >= dp[i - 1][j]) {
            ra.push((None, Some(j - 1)));
            j -= 1;
        } else {
            ra.push((Some(i - 1), None));
            i -= 1;
        }
    }
    ra.reverse();
    ra
}

fn do_giong(a: &str, b: &str) -> f64 {
    let ta = tach_tu(&chuan_hoa(a));
    let tb = tach_tu(&chuan_hoa(b));
    if ta.is_empty() && tb.is_empty() {
        return 1.0;
    }
    let chung = lcs_do_dai(&ta, &tb);
    let mau = ta.len().max(tb.len());
    if mau == 0 { 0.0 } else { chung as f64 / mau as f64 }
}

fn lcs_do_dai(a: &[String], b: &[String]) -> usize {
    let n = a.len();
    let m = b.len();
    let mut prev = vec![0usize; m + 1];
    let mut cur = vec![0usize; m + 1];
    for i in 1..=n {
        for j in 1..=m {
            cur[j] = if a[i - 1] == b[j - 1] { prev[j - 1] + 1 } else { prev[j].max(cur[j - 1]) };
        }
        std::mem::swap(&mut prev, &mut cur);
        cur.fill(0);
    }
    prev[m]
}

fn lech_tu(trai: &str, phai: &str) -> Vec<ManhTu> {
    let a = tach_tu(&chuan_hoa(trai));
    let b = tach_tu(&chuan_hoa(phai));
    let cap = lcs_cap(&a, &b);
    let mut ra: Vec<ManhTu> = Vec::new();
    for (it, ip) in cap {
        let (loai, chu) = match (it, ip) {
            (Some(i), Some(_)) => (LoaiThayDoi::Giong, a[i].clone()),
            (Some(i), None) => (LoaiThayDoi::Bot, a[i].clone()),
            (None, Some(j)) => (LoaiThayDoi::Them, b[j].clone()),
            (None, None) => continue,
        };
        if let Some(cuoi) = ra.last_mut() {
            if cuoi.loai == loai {
                cuoi.chu.push(' ');
                cuoi.chu.push_str(&chu);
                continue;
            }
        }
        ra.push(ManhTu { loai, chu });
    }
    ra
}

fn gop_sua(muc: Vec<MucSoSanh>) -> Vec<MucSoSanh> {
    let mut ra = Vec::new();
    let mut i = 0;
    while i < muc.len() {
        if matches!(muc[i].loai, LoaiThayDoi::Bot | LoaiThayDoi::Them) {
            let mut bot = Vec::new();
            let mut them = Vec::new();
            while i < muc.len() && matches!(muc[i].loai, LoaiThayDoi::Bot | LoaiThayDoi::Them) {
                if muc[i].loai == LoaiThayDoi::Bot {
                    bot.push(muc[i].clone());
                } else {
                    them.push(muc[i].clone());
                }
                i += 1;
            }
            ra.extend(ghep_cum(bot, them));
        } else {
            ra.push(muc[i].clone());
            i += 1;
        }
    }
    ra
}

fn ghep_cum(bot: Vec<MucSoSanh>, them: Vec<MucSoSanh>) -> Vec<MucSoSanh> {
    let mut ra = Vec::new();
    let mut ib = 0;
    let mut it = 0;
    while ib < bot.len() && it < them.len() {
        let trai = bot[ib].trai.as_deref().unwrap_or("");
        let phai = them[it].phai.as_deref().unwrap_or("");
        if do_giong(trai, phai) >= 0.3 {
            ra.push(MucSoSanh {
                loai: LoaiThayDoi::Sua,
                nhan_trai: bot[ib].nhan_trai.clone(),
                nhan_phai: them[it].nhan_phai.clone(),
                trai: bot[ib].trai.clone(),
                phai: them[it].phai.clone(),
                tu: lech_tu(trai, phai),
            });
            ib += 1;
            it += 1;
        } else {
            ra.push(bot[ib].clone());
            ib += 1;
        }
    }
    ra.extend(bot[ib..].iter().cloned());
    ra.extend(them[it..].iter().cloned());
    ra
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(nhan: &str, chu: &str) -> DongVanBan {
        DongVanBan { nhan: nhan.into(), chu: chu.into() }
    }

    #[test]
    fn giong_nhau_khong_co_khac() {
        let a = vec![d("1", "Kính gửi Sở Y tỉnh X"), d("2", "Đề nghị ông Nguyễn Văn A báo cáo")];
        let kq = so_sanh(&a, &a, "A", "B");
        assert!(!kq.co_khac());
        assert_eq!(kq.so_giong, 2);
        assert!(kq.muc.is_empty());
    }

    #[test]
    fn bo_qua_khoang_trang() {
        let trai = vec![d("1", "Kính gửi   Sở Y tỉnh X")];
        let phai = vec![d("1", "Kính gửi Sở Y tỉnh X")];
        let kq = so_sanh(&trai, &phai, "A", "B");
        assert!(!kq.co_khac());
    }

    #[test]
    fn them_bot_va_sua() {
        let trai = vec![
            d("1", "Kính gửi Sở Y tỉnh X"),
            d("2", "Đề nghị ông Nguyễn Văn A báo cáo"),
            d("3", "Nơi nhận như trên"),
        ];
        let phai = vec![
            d("1", "Kính gửi Sở Y tỉnh X"),
            d("2", "Đề nghị bà Trần Văn B báo cáo"),
            d("4", "Lưu hồ sơ"),
        ];
        let kq = so_sanh(&trai, &phai, "Bản cũ", "Bản mới");
        assert_eq!(kq.so_sua, 1);
        assert_eq!(kq.so_bot, 1);
        assert_eq!(kq.so_them, 1);
        assert_eq!(kq.muc[0].loai, LoaiThayDoi::Sua);
        assert!(kq.muc[0].tu.iter().any(|t| t.loai == LoaiThayDoi::Bot && t.chu.contains("Nguyễn")));
        assert!(kq.muc[0].tu.iter().any(|t| t.loai == LoaiThayDoi::Them && t.chu.contains("Trần")));
    }

    #[test]
    fn them_doan_moi() {
        let trai = vec![d("1", "Kính gửi Sở Y tỉnh X")];
        let phai = vec![d("1", "Kính gửi Sở Y tỉnh X"), d("2", "Trân trọng cảm ơn")];
        let kq = so_sanh(&trai, &phai, "A", "B");
        assert_eq!(kq.so_them, 1);
        assert_eq!(kq.so_sua, 0);
        assert_eq!(kq.muc[0].phai.as_deref(), Some("Trân trọng cảm ơn"));
    }

    #[test]
    fn spec_mau_co_dong() {
        let spec = Spec::tu_json(
            r#"{
                "loai": "cong_van",
                "so": "12",
                "trich_yeu": "V/v báo cáo tiến độ",
                "kinh_gui": "Sở Y tỉnh X",
                "noi_dung": ["Kính gửi Sở Y tỉnh X,", "Đề nghị ông Nguyễn Văn A báo cáo."],
                "noi_nhan": ["Như trên;", "Lưu: VT."],
                "ky": {"quyen_han": "", "chuc_vu": "GIÁM ĐỐC", "ho_ten": "Nguyễn Văn A"}
            }"#,
        )
        .expect("spec mẫu");
        let ds = dong_tu_spec(&spec);
        assert!(ds.iter().any(|d| d.nhan == "Trích yếu" && d.chu.contains("báo cáo tiến độ")));
        assert!(ds.iter().any(|d| d.chu.contains("Nguyễn Văn A")));
        let kq = so_sanh(&ds, &ds, "A", "B");
        assert!(!kq.co_khac());
    }
}
