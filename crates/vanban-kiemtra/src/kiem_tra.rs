//! Rà soát thể thức một file .docx theo NĐ 30/2020/NĐ-CP.

use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

use crate::docx::{CanLe, TaiLieu};
use crate::loi::LoiKiemTra;
use crate::phu_luc::ra_phu_luc;
use crate::vien_dan::ra_vien_dan;

/// Kết quả rà soát: danh sách dòng `[LỖI]` / `[CẢNH BÁO]` / `[ĐẠT]`.
#[derive(Debug, Clone)]
pub struct KetQuaKiemTra {
    pub loi: Vec<String>,
    pub canh_bao: Vec<String>,
    pub dat: Vec<String>,
}

impl KetQuaKiemTra {
    pub fn so_loi(&self) -> usize {
        self.loi.len()
    }

    /// Các dòng như bản Python in ra (không gồm dòng tiêu đề).
    pub fn dong(&self) -> Vec<String> {
        let mut d = Vec::new();
        for x in &self.loi {
            d.push(format!("[LỖI] {x}"));
        }
        for x in &self.canh_bao {
            d.push(format!("[CẢNH BÁO] {x}"));
        }
        for x in &self.dat {
            d.push(format!("[ĐẠT] {x}"));
        }
        d
    }

    /// In ra stdout đúng định dạng `kiem_tra.py`.
    pub fn in_ra(&self, duong_dan: &Path) {
        println!("=== KẾT QUẢ RÀ SOÁT: {}", duong_dan.display());
        for dong in self.dong() {
            println!("{dong}");
        }
        println!("--- {} lỗi, {} cảnh báo", self.loi.len(), self.canh_bao.len());
    }
}

fn re(pat: &'static str) -> Regex {
    Regex::new(pat).expect("regex hợp lệ")
}

fn tieu_ngu_dung() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"Độc lập\s*-\s*Tự do\s*-\s*Hạnh phúc"))
}
fn tieu_ngu_gach_dai() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"Độc lập\s*[–—]\s*Tự do"))
}
fn khoang_trang_ky_hieu() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"/\s+\S|\S\s+-|-\s+\S"))
}
fn dia_danh_co_nam() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"[^\n,]+, ngày[^\n]*năm\s*\d{4}"))
}
fn dia_danh_chua_nam() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"[^\n,]+, ngày[^\n]*tháng[^\n]*năm"))
}
fn dia_danh_nam() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"[^\n,]+, ngày[^\n]*năm"))
}
fn ngay_thang_so() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"ngày (\d+) tháng (\d+)"))
}
fn so_qd() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"SỐ\s+([\w./-]+)"))
}
fn so_trung_cau() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"Văn bản trưng cầu giám định số:\s*([\w./-]+)"))
}
fn danh_so_liet_ke() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"(?m)^(\d+)\) "))
}
fn so_ky_hieu() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"Số:\s*([^\n]*)"))
}
fn luu_vt() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"Lưu:\s*VT"))
}
fn quyen_han() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"\b(KT|TM|Q|TL|TUQ)\.\s"))
}
fn ket_thuc() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"\./\."))
}
fn khoang_truoc_dau() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r" [,;.:]"))
}

fn muc_regex(i: usize, x: &str) -> Regex {
    Regex::new(&format!(r"{i}\.\s*{}", regex::escape(x))).expect("regex mục")
}

fn them(dk: bool, dat: &mut Vec<String>, loi: &mut Vec<String>, cau: String) {
    if dk {
        dat.push(cau);
    } else {
        loi.push(cau);
    }
}

/// A4 dọc, hoặc ngang khi văn bản có bảng rộng.
fn la_a4(rong: f64, cao: f64) -> bool {
    (rong, cao) == (21.0, 29.7) || (rong, cao) == (29.7, 21.0)
}

/// Rà soát tài liệu đã đọc.
pub fn kiem_tra_tai_lieu(doc: &TaiLieu) -> KetQuaKiemTra {
    let mut loi = Vec::new();
    let mut cb = Vec::new();
    let mut ok = Vec::new();

    them(
        la_a4(doc.rong_cm, doc.cao_cm),
        &mut ok,
        &mut loi,
        format!("Khổ giấy {}x{} cm (yêu cầu A4 21x29,7)", doc.rong_cm, doc.cao_cm),
    );
    let rng = [("trên", doc.le_tren, 2.0, 2.5), ("dưới", doc.le_duoi, 2.0, 2.5), ("trái", doc.le_trai, 3.0, 3.5), ("phải", doc.le_phai, 1.5, 2.0)];
    for (ten, gt, a, b) in rng {
        them(a <= gt && gt <= b, &mut ok, &mut loi, format!("Lề {ten} {gt} cm (quy định {a}-{b} cm)"));
    }

    for (i, p) in doc.cac_phan.iter().enumerate().skip(1) {
        if !la_a4(p.rong_cm, p.cao_cm) {
            loi.push(format!("Phần {}: khổ giấy {}x{} cm (yêu cầu A4)", i + 1, p.rong_cm, p.cao_cm));
        }
        let le = [("trên", p.le_tren, 2.0, 2.5), ("dưới", p.le_duoi, 2.0, 2.5), ("trái", p.le_trai, 3.0, 3.5), ("phải", p.le_phai, 1.5, 2.0)];
        for (ten, gt, a, b) in le {
            if !(a..=b).contains(&gt) {
                loi.push(format!("Phần {}: lề {ten} {gt} cm (quy định {a}-{b} cm)", i + 1));
            }
        }
    }

    let paras: Vec<_> = doc.moi_doan().collect();
    let full = doc.van_ban_day_du();
    let mut fonts = std::collections::BTreeSet::new();
    for p in &paras {
        for r in &p.runs {
            if !r.chu.trim().is_empty() {
                if let Some(f) = &r.phong {
                    fonts.insert(f.clone());
                }
            }
        }
    }
    if let Some(nf) = &doc.phong_normal {
        fonts.insert(nf.clone());
    }
    let bad: Vec<_> = fonts.iter().filter(|f| !f.contains("Times New Roman")).cloned().collect();
    let ds_phong = if fonts.is_empty() { "mặc định".into() } else { fonts.iter().cloned().collect::<Vec<_>>().join(", ") };
    if bad.is_empty() {
        ok.push(format!("Phông chữ: {ds_phong}"));
    } else {
        loi.push(format!("Phông chữ: {ds_phong} — phải dùng Times New Roman (Unicode TCVN 6909)"));
    }

    let la_kl = full.contains("KẾT LUẬN GIÁM ĐỊNH");
    let la_gn = full.contains("VĂN BẢN GHI NHẬN") && full.contains("GIÁM ĐỊNH");
    let la_gd = la_kl || la_gn;

    them(full.contains("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM"), &mut ok, &mut loi, "Quốc hiệu 'CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM'".into());
    if tieu_ngu_dung().is_match(&full) {
        ok.push("Tiêu ngữ".into());
    } else if tieu_ngu_gach_dai().is_match(&full) {
        loi.push("Tiêu ngữ dùng gạch dài '–' — NĐ 30 dùng gạch nối '-' có cách chữ".into());
    } else {
        loi.push("Thiếu tiêu ngữ 'Độc lập - Tự do - Hạnh phúc'".into());
    }

    if la_kl {
        let muc = [
            "Người giám định tư pháp",
            "Người trưng cầu giám định",
            "Thông tin xác định đối tượng giám định",
            "Thời gian tiếp nhận văn bản trưng cầu",
            "Nội dung yêu cầu giám định",
            "Phương pháp thực hiện giám định",
            "Kết luận về đối tượng giám định",
            "Thời gian, địa điểm hoàn thành",
        ];
        for (i, x) in muc.iter().enumerate() {
            let i = i + 1;
            them(muc_regex(i, x).is_match(&full), &mut ok, &mut loi, format!("Mục {i}. {x}"));
        }
        if let (Some(tq), Some(vb)) = (so_qd().captures(&full), so_trung_cau().captures(&full)) {
            let a = tq[1].trim_end_matches('.');
            let b = vb[1].trim_end_matches('.');
            if a != b {
                loi.push(format!("Số QĐ trưng cầu ở tên văn bản ({}) khác mục 2c ({})", &tq[1], &vb[1]));
            }
        }
        if !full.contains("CHỮ KÝ CÁC THÀNH VIÊN") {
            loi.push("Thiếu phần chữ ký các thành viên giám định".into());
        }
        if !full.contains("XÁC NHẬN CỦA SỞ") {
            cb.push("Thiếu phần xác nhận của Sở".into());
        }
        let n: Vec<String> = danh_so_liet_ke().captures_iter(&full).map(|c| c[1].to_string()).collect();
        if !n.is_empty() {
            let so: Vec<i32> = n.iter().filter_map(|x| x.parse().ok()).collect();
            let dung: Vec<i32> = (1..=so.len() as i32).collect();
            if so != dung {
                cb.push(format!("Đánh số liệt kê 1), 2)… bị nhảy: {}", n.join(", ")));
            }
        }
    }
    if la_gn {
        for (i, x) in ["Tình trạng tài liệu", "Thời gian, địa điểm thực hiện giám định", "Nội dung, diễn biến quá trình", "Những vấn đề phát sinh"]
            .iter()
            .enumerate()
        {
            let i = i + 1;
            them(muc_regex(i, x).is_match(&full), &mut ok, &mut loi, format!("Mục {i}. {x}"));
        }
        if !full.contains("CÁC GIÁM ĐỊNH VIÊN") {
            loi.push("Thiếu phần chữ ký các giám định viên".into());
        }
    }

    if !la_gd {
        if let Some(mm) = so_ky_hieu().captures(&full) {
            let skh = mm[1].trim();
            ok.push(format!("Số, ký hiệu: '{skh}'"));
            let sau = skh.split_once('/').map(|(_, s)| s).unwrap_or(skh);
            if khoang_trang_ky_hieu().is_match(sau) {
                cb.push(format!("Ký hiệu có khoảng trắng thừa: '{skh}'"));
            }
        } else {
            loi.push("Thiếu 'Số:' ký hiệu văn bản".into());
        }
    }

    let mut d = dia_danh_co_nam().find(&full);
    if d.is_none() && dia_danh_chua_nam().is_match(&full) {
        cb.push("Dòng địa danh, ngày tháng chưa ghi năm (nên ghi sẵn năm, để trống ngày/tháng cho văn thư)".into());
        d = dia_danh_nam().find(&full);
    }
    if !la_gn {
        if let Some(m) = d {
            ok.push(format!("Địa danh, ngày tháng: '{}'", m.as_str().trim()));
            if let Some(dd) = ngay_thang_so().captures(m.as_str()) {
                if dd[1].parse::<i32>().unwrap_or(0) < 10 && !dd[1].starts_with('0') {
                    loi.push("Ngày < 10 phải ghi thêm số 0 phía trước".into());
                }
                if dd[2].parse::<i32>().unwrap_or(0) < 3 && !dd[2].starts_with('0') {
                    loi.push("Tháng 1, 2 phải ghi thêm số 0 phía trước".into());
                }
            }
        } else {
            loi.push("Thiếu địa danh, ngày tháng năm".into());
        }
    }
    if !la_gn {
        for p in &paras {
            if p.chu.contains(", ngày") && p.chu.contains("năm") {
                if !p.runs.iter().any(|r| !r.chu.trim().is_empty() && r.nghieng == Some(true)) {
                    cb.push("Dòng địa danh, ngày tháng nên in nghiêng".into());
                }
                break;
            }
        }
    }

    let nn: Vec<_> = paras.iter().filter(|p| p.chu.trim().starts_with("Nơi nhận")).collect();
    if !la_gd {
        if let Some(p) = nn.first() {
            let r: Vec<_> = p.runs.iter().filter(|x| !x.chu.trim().is_empty()).collect();
            if let Some(dau) = r.first() {
                if !(dau.dam == Some(true) && dau.nghieng == Some(true)) {
                    cb.push("'Nơi nhận:' phải in đậm nghiêng, cỡ 12".into());
                }
            }
            if let Some(sz) = doc.co_chu_doan(p) {
                if sz != 12.0 {
                    cb.push(format!("'Nơi nhận:' cỡ {sz} (quy định 12)"));
                }
            }
            ok.push("Có 'Nơi nhận'".into());
        } else {
            loi.push("Thiếu 'Nơi nhận'".into());
        }
        if !luu_vt().is_match(&full) {
            cb.push("Nơi nhận nên có '- Lưu: VT, <đơn vị soạn thảo>.'".into());
        }
    }

    if full.contains("V/v") {
        ok.push("Có trích yếu 'V/v' (công văn)".into());
    }
    if quyen_han().is_match(&full) || full.contains("\nGIÁM ĐỐC\n") {
        ok.push("Có quyền hạn, chức vụ người ký".into());
    } else if !la_gn {
        cb.push("Không thấy quyền hạn, chức vụ người ký (KT./TM./GIÁM ĐỐC...)".into());
    }

    let body: Vec<_> = doc.doan_than.iter().filter(|p| p.chu.trim().chars().count() > 60).collect();
    if !body.is_empty() {
        let mut sizes: Vec<f64> = body.iter().filter_map(|p| doc.co_chu_doan(p)).collect();
        sizes.sort_by(|a, b| a.partial_cmp(b).unwrap());
        sizes.dedup();
        if !sizes.is_empty() && !sizes.iter().all(|x| (13.0..=14.0).contains(x)) {
            loi.push(format!("Cỡ chữ nội dung {} (quy định 13-14)", dinh_dang_ds_so(&sizes)));
        } else {
            let hien = if sizes.is_empty() { "mặc định".into() } else { dinh_dang_ds_so(&sizes) };
            ok.push(format!("Cỡ chữ nội dung {hien}"));
        }
        let nj = body.iter().filter(|p| !matches!(p.can_le, Some(CanLe::DeuHaiBen) | None | Some(CanLe::Giua))).count();
        let nj2 = body.iter().filter(|p| p.can_le.is_none()).count();
        if nj > 0 {
            cb.push(format!("{nj} đoạn nội dung không căn đều hai bên"));
        }
        if nj2 > 0 {
            cb.push(format!("{nj2} đoạn nội dung căn mặc định (trái) — nên căn đều hai bên"));
        }
        let ind: Vec<_> = body.iter().filter(|p| p.thut_dau_dong_cm.is_some() && p.can_le != Some(CanLe::Giua)).collect();
        let mut vals: Vec<f64> = ind.iter().filter_map(|p| p.thut_dau_dong_cm.map(|v| (v * 100.0).round_ties_even() / 100.0)).collect();
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        vals.dedup();
        let badind: Vec<f64> = vals.iter().copied().filter(|v| !(0.95..=1.27).contains(v)).collect();
        if !badind.is_empty() {
            cb.push(format!("Thụt đầu dòng {} cm (quy định 1-1,27 cm)", dinh_dang_ds_so(&badind)));
        }
        if ind.len() < body.len() / 2 {
            cb.push("Nhiều đoạn nội dung không thụt đầu dòng".into());
        }
        let mut ls: Vec<f64> = body.iter().filter_map(|p| p.gian_dong).collect();
        ls.sort_by(|a, b| a.partial_cmp(b).unwrap());
        ls.dedup();
        if ls.iter().any(|x| *x > 1.5) {
            loi.push(format!("Giãn dòng {} vượt 1,5 lines", dinh_dang_ds_so(&ls)));
        }
    }

    if let Some(st) = &doc.so_trang {
        let truoc = cb.len();
        if st.chan_trang {
            cb.push("Số trang đặt ở chân trang; quy định đặt trong phần lề trên".into());
        }
        if st.can_le != Some(CanLe::Giua) {
            cb.push("Số trang không canh giữa theo chiều ngang".into());
        }
        if let Some(co) = st.co.filter(|c| !(13.0..=14.0).contains(c)) {
            cb.push(format!("Số trang cỡ {co} (quy định 13-14)"));
        }
        if doc.so_o_trang_dau {
            cb.push("Trang 1 không được hiện số trang".into());
        }
        if let Some(n) = doc.cac_phan[0].so_trang_bat_dau.filter(|n| *n != 1) {
            cb.push(format!("Số trang bắt đầu từ {n}; quy định đánh từ số 1"));
        }
        if cb.len() == truoc {
            ok.push("Đánh số trang đúng quy định (giữa, lề trên, ẩn ở trang 1)".into());
        }
    } else {
        cb.push("Chưa đánh số trang (bắt buộc nếu văn bản > 1 trang; giữa, trên đầu trang, cỡ 13-14)".into());
    }

    let (so_phu_luc, loi_pl, cb_pl) = ra_phu_luc(doc);
    if so_phu_luc > 0 && loi_pl.is_empty() && cb_pl.is_empty() {
        ok.push(format!("Phụ lục: {so_phu_luc}, đúng cách trình bày"));
    }
    loi.extend(loi_pl);
    cb.extend(cb_pl);

    // Kết luận giám định có cách ghi riêng. Dòng căn giữa (trích yếu, "Kèm theo …") không phải viện dẫn.
    if !la_gd {
        let vd = ra_vien_dan(doc.doan_than.iter().filter(|p| p.can_le != Some(CanLe::Giua)).map(|p| p.chu.as_str()));
        if vd.so_van_ban > 0 && vd.canh_bao.is_empty() {
            ok.push(format!("Viện dẫn {} văn bản, đúng cách ghi", vd.so_van_ban));
        }
        cb.extend(vd.canh_bao);
    }

    if ket_thuc().is_match(&full) {
        ok.push("Có dấu kết thúc './.'".into());
    } else {
        cb.push("Không thấy dấu kết thúc './.' ở cuối nội dung (hoặc 'Trân trọng./.')".into());
    }
    if full.contains("Uỷ") || full.contains("Hoá") {
        cb.push("Dùng kiểu bỏ dấu cũ ('Uỷ', 'Hoá') lẫn kiểu mới ('Ủy', 'Hóa') — nên thống nhất".into());
    }
    if khoang_truoc_dau().is_match(&full) {
        cb.push("Có khoảng trắng trước dấu câu".into());
    }
    if doc.doan_than.iter().map(|p| p.chu.as_str()).collect::<Vec<_>>().join("\n").contains("  ") {
        cb.push("Có hai khoảng trắng liên tiếp trong nội dung".into());
    }

    KetQuaKiemTra { loi, canh_bao: cb, dat: ok }
}

fn dinh_dang_ds_so(ds: &[f64]) -> String {
    let mut s = String::from("[");
    for (i, x) in ds.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        if x.fract() == 0.0 {
            s.push_str(&format!("{x:.1}"));
        } else {
            s.push_str(&format!("{x}"));
        }
    }
    s.push(']');
    s
}

/// Đọc file .docx rồi rà soát.
pub fn kiem_tra_file(duong_dan: &Path) -> Result<KetQuaKiemTra, LoiKiemTra> {
    let doc = crate::docx::doc_file(duong_dan)?;
    Ok(kiem_tra_tai_lieu(&doc))
}
