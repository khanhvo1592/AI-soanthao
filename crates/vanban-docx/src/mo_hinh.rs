//! Mô hình tài liệu tối giản (đoạn, đoạn chữ, bảng) và cách ghi ra WordprocessingML.
//!
//! Đơn vị và cách làm tròn theo đúng python-docx để file sinh ra khớp bản Python:
//! cm → EMU (cắt phần lẻ) → twips (làm tròn kiểu ngân hàng).

use std::fmt::Write as _;

pub const PHONG: &str = "Times New Roman";

/// cm → twips như `Cm(x).twips` của python-docx.
pub fn twips_cm(cm: f64) -> i64 {
    let emu = (cm * 360_000.0).trunc();
    (emu / 635.0).round_ties_even() as i64
}

/// pt → twips như `Pt(x).twips`.
pub fn twips_pt(pt: f64) -> i64 {
    let emu = (pt * 12_700.0).trunc();
    (emu / 635.0).round_ties_even() as i64
}

/// cm → twips kiểu `int(cm * 567)` (dùng cho độ rộng, thụt lề của bảng).
pub fn twips_cm_567(cm: f64) -> i64 {
    (cm * 567.0).trunc() as i64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanLe {
    #[default]
    DeuHaiBen,
    Giua,
    Trai,
    Phai,
}

impl CanLe {
    pub(crate) fn xml(self) -> &'static str {
        match self {
            Self::DeuHaiBen => "both",
            Self::Giua => "center",
            Self::Trai => "left",
            Self::Phai => "right",
        }
    }
}

/// Một đoạn chữ cùng định dạng.
#[derive(Debug, Clone, PartialEq)]
pub struct DoanChu {
    pub chu: String,
    pub co: f64,
    /// `None`: không ghi (kế thừa); `Some(false)`: ghi tắt rõ ràng như python-docx.
    pub dam: Option<bool>,
    pub nghieng: Option<bool>,
    pub gach_chan: bool,
}

impl DoanChu {
    pub fn moi(chu: impl Into<String>, co: f64, dam: bool, nghieng: bool) -> Self {
        Self { chu: chu.into(), co, dam: Some(dam), nghieng: Some(nghieng), gach_chan: false }
    }
}

/// Giãn dòng: bội số (1,0 = đơn) hoặc chính xác (pt).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GianDong {
    BoiSo(f64),
    ChinhXac(f64),
}

/// Một đoạn văn với định dạng đoạn.
#[derive(Debug, Clone, PartialEq)]
pub struct Doan {
    pub can_le: Option<CanLe>,
    pub truoc: f64,
    pub sau: f64,
    pub gian_dong: GianDong,
    pub thut_dau_dong: Option<f64>,
    pub le_trai: Option<f64>,
    pub le_phai: Option<f64>,
    pub giu_voi_sau: bool,
    pub vien_duoi: bool,
    pub chu: Vec<DoanChu>,
}

impl Default for Doan {
    fn default() -> Self {
        Self {
            can_le: None,
            truoc: 0.0,
            sau: 0.0,
            gian_dong: GianDong::BoiSo(1.0),
            thut_dau_dong: None,
            le_trai: None,
            le_phai: None,
            giu_voi_sau: false,
            vien_duoi: false,
            chu: Vec::new(),
        }
    }
}

impl Doan {
    pub fn co_chu(&self) -> bool {
        self.chu.iter().any(|d| !d.chu.trim().is_empty())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum KieuBang {
    /// Bảng bố cục không viền (phần đầu, chữ ký): cố định độ rộng, lề ô 57 twips.
    BoCuc { thut_trai: f64 },
    /// Bảng số liệu có kẻ ô, căn giữa trang.
    Luoi { cot_luoi: Vec<i64> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hang {
    /// Mỗi ô là danh sách đoạn (rỗng thì tự thêm một đoạn trống khi ghi).
    pub o: Vec<Vec<Doan>>,
    pub khong_tach: bool,
    /// Lặp lại ở đầu mỗi trang khi bảng dài qua trang.
    pub lap_lai: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bang {
    pub kieu: KieuBang,
    /// Độ rộng các cột (cm).
    pub rong: Vec<f64>,
    pub hang: Vec<Hang>,
}

impl Bang {
    pub fn bo_cuc(rong: Vec<f64>, thut_trai: f64, so_hang: usize) -> Self {
        let n = rong.len();
        Self {
            kieu: KieuBang::BoCuc { thut_trai },
            rong,
            hang: (0..so_hang).map(|_| Hang { o: vec![Vec::new(); n], khong_tach: false, lap_lai: false }).collect(),
        }
    }

    /// Đặt "giữ với đoạn sau" cho mọi đoạn trong hàng.
    pub fn giu_hang_voi_sau(&mut self, i: usize) {
        for o in &mut self.hang[i].o {
            for d in o {
                d.giu_voi_sau = true;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PhanTu {
    Doan(Doan),
    Bang(Bang),
    /// Hết một phần (section); phần sau sang trang mới.
    HetPhan(PhanTrang),
}

/// Hướng giấy và cách đánh số trang của một phần.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhanTrang {
    pub ngang: bool,
    /// Phần của phụ lục (trang đầu đánh số lại từ 1).
    pub phu_luc: bool,
    /// Phần mở đầu văn bản hoặc phụ lục: trang đầu không hiện số.
    pub trang_dau: bool,
}

impl Default for PhanTrang {
    fn default() -> Self {
        Self { ngang: false, phu_luc: false, trang_dau: true }
    }
}

/// Danh sách phần tử của thân văn bản.
#[derive(Debug, Default)]
pub struct Than {
    pub phan_tu: Vec<PhanTu>,
    /// Phần đang ghi (phần cuối khi dựng xong).
    pub phan: PhanTrang,
}

impl Than {
    /// Kết thúc phần đang ghi, sang phần mới.
    pub fn sang_phan(&mut self, moi: PhanTrang) {
        // dòng trống đệm sau bảng có thể tràn thành một trang trắng
        if matches!(self.phan_tu.last(), Some(PhanTu::Doan(d)) if d.chu.is_empty() && !d.vien_duoi) {
            self.phan_tu.pop();
        }
        self.phan_tu.push(PhanTu::HetPhan(self.phan));
        self.phan = moi;
    }

    /// Đổi hướng giấy nếu khác hướng hiện tại; số trang chạy tiếp.
    pub fn xoay(&mut self, ngang: bool) {
        if self.phan.ngang != ngang {
            self.sang_phan(PhanTrang { ngang, trang_dau: false, ..self.phan });
        }
    }

    pub fn them(&mut self, d: Doan) {
        self.phan_tu.push(PhanTu::Doan(d));
    }

    pub fn them_bang(&mut self, b: Bang) -> usize {
        self.phan_tu.push(PhanTu::Bang(b));
        self.phan_tu.len() - 1
    }

    pub fn bang_mut(&mut self, i: usize) -> &mut Bang {
        match &mut self.phan_tu[i] {
            PhanTu::Bang(b) => b,
            _ => unreachable!("chỉ số {i} không phải bảng"),
        }
    }

    /// Đoạn có chữ cuối cùng ở thân (ngoài bảng) đi cùng khối sau nó (giống bản Python).
    pub fn giu_doan_cuoi_voi_sau(&mut self) {
        if let Some(d) = self.phan_tu.iter_mut().rev().find_map(|p| match p {
            PhanTu::Doan(d) if d.co_chu() => Some(d),
            _ => None,
        }) {
            d.giu_voi_sau = true;
        }
    }
}

// ---------------- ghi XML ----------------

pub fn thoat(s: &str) -> String {
    let mut kq = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => kq.push_str("&amp;"),
            '<' => kq.push_str("&lt;"),
            '>' => kq.push_str("&gt;"),
            '"' => kq.push_str("&quot;"),
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => kq.push(c),
        }
    }
    kq
}

fn so(x: f64) -> String {
    // twips/sz là số nguyên trong XML
    format!("{}", x.round_ties_even() as i64)
}

pub fn ghi_doan_chu(x: &mut String, d: &DoanChu) {
    x.push_str("<w:r><w:rPr>");
    let _ = write!(x, r#"<w:rFonts w:ascii="{PHONG}" w:hAnsi="{PHONG}" w:eastAsia="{PHONG}" w:cs="{PHONG}"/>"#);
    match d.dam {
        Some(true) => x.push_str("<w:b/>"),
        Some(false) => x.push_str(r#"<w:b w:val="0"/>"#),
        None => {}
    }
    match d.nghieng {
        Some(true) => x.push_str("<w:i/>"),
        Some(false) => x.push_str(r#"<w:i w:val="0"/>"#),
        None => {}
    }
    let _ = write!(x, r#"<w:sz w:val="{}"/>"#, so(d.co * 2.0));
    if d.gach_chan {
        x.push_str(r#"<w:u w:val="single"/>"#);
    }
    x.push_str("</w:rPr>");
    // "\n" → ngắt dòng, "\t" → tab (như add_run của python-docx)
    let mut dau = true;
    for dong in d.chu.split('\n') {
        if !dau {
            x.push_str("<w:br/>");
        }
        dau = false;
        let mut dau_tab = true;
        for phan in dong.split('\t') {
            if !dau_tab {
                x.push_str("<w:tab/>");
            }
            dau_tab = false;
            if phan.is_empty() {
                continue;
            }
            let giu = phan.starts_with(char::is_whitespace) || phan.ends_with(char::is_whitespace);
            x.push_str(if giu { r#"<w:t xml:space="preserve">"# } else { "<w:t>" });
            x.push_str(&thoat(phan));
            x.push_str("</w:t>");
        }
    }
    x.push_str("</w:r>");
}

pub fn ghi_doan(x: &mut String, d: &Doan) {
    x.push_str("<w:p><w:pPr>");
    if d.giu_voi_sau {
        x.push_str("<w:keepNext/>");
    }
    if d.vien_duoi {
        x.push_str(r#"<w:pBdr><w:bottom w:val="single" w:sz="6" w:space="1" w:color="000000"/></w:pBdr>"#);
    }
    let (dong, quy_tac) = match d.gian_dong {
        GianDong::BoiSo(b) => ((240.0 * b).round_ties_even() as i64, "auto"),
        GianDong::ChinhXac(pt) => (twips_pt(pt), "exact"),
    };
    let _ = write!(
        x,
        r#"<w:spacing w:before="{}" w:after="{}" w:line="{dong}" w:lineRule="{quy_tac}"/>"#,
        twips_pt(d.truoc),
        twips_pt(d.sau)
    );
    if d.thut_dau_dong.is_some() || d.le_trai.is_some() || d.le_phai.is_some() {
        x.push_str("<w:ind");
        if let Some(v) = d.le_trai {
            let _ = write!(x, r#" w:left="{}""#, twips_cm(v));
        }
        if let Some(v) = d.le_phai {
            let _ = write!(x, r#" w:right="{}""#, twips_cm(v));
        }
        if let Some(v) = d.thut_dau_dong {
            let _ = write!(x, r#" w:firstLine="{}""#, twips_cm(v));
        }
        x.push_str("/>");
    }
    if let Some(c) = d.can_le {
        let _ = write!(x, r#"<w:jc w:val="{}"/>"#, c.xml());
    }
    x.push_str("</w:pPr>");
    for c in &d.chu {
        ghi_doan_chu(x, c);
    }
    x.push_str("</w:p>");
}

fn ghi_vien(x: &mut String, co_vien: bool) {
    x.push_str("<w:tblBorders>");
    for canh in ["top", "left", "bottom", "right", "insideH", "insideV"] {
        if co_vien {
            let _ = write!(x, r#"<w:{canh} w:val="single" w:sz="4" w:space="0" w:color="000000"/>"#);
        } else {
            let _ = write!(x, r#"<w:{canh} w:val="nil"/>"#);
        }
    }
    x.push_str("</w:tblBorders>");
}

pub fn ghi_bang(x: &mut String, b: &Bang) {
    x.push_str("<w:tbl><w:tblPr>");
    let cot_luoi: Vec<i64> = match &b.kieu {
        KieuBang::BoCuc { thut_trai } => {
            let tong: f64 = b.rong.iter().sum();
            let _ = write!(x, r#"<w:tblW w:w="{}" w:type="dxa"/>"#, twips_cm_567(tong));
            x.push_str(r#"<w:jc w:val="left"/>"#);
            if *thut_trai != 0.0 {
                let _ = write!(x, r#"<w:tblInd w:w="{}" w:type="dxa"/>"#, twips_cm_567(*thut_trai));
            }
            ghi_vien(x, false);
            x.push_str(r#"<w:tblLayout w:type="fixed"/>"#);
            x.push_str(r#"<w:tblCellMar><w:left w:w="57" w:type="dxa"/><w:right w:w="57" w:type="dxa"/></w:tblCellMar>"#);
            b.rong.iter().map(|&w| twips_cm(w)).collect()
        }
        KieuBang::Luoi { cot_luoi } => {
            x.push_str(r#"<w:tblW w:w="0" w:type="auto"/>"#);
            x.push_str(r#"<w:jc w:val="center"/>"#);
            ghi_vien(x, true);
            cot_luoi.clone()
        }
    };
    x.push_str(r#"<w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0" w:firstColumn="1" w:lastColumn="0" w:noHBand="0" w:noVBand="1"/>"#);
    x.push_str("</w:tblPr><w:tblGrid>");
    for w in &cot_luoi {
        let _ = write!(x, r#"<w:gridCol w:w="{w}"/>"#);
    }
    x.push_str("</w:tblGrid>");
    for h in &b.hang {
        x.push_str("<w:tr>");
        if h.khong_tach || h.lap_lai {
            x.push_str("<w:trPr>");
            if h.khong_tach {
                x.push_str("<w:cantSplit/>");
            }
            if h.lap_lai {
                x.push_str("<w:tblHeader/>");
            }
            x.push_str("</w:trPr>");
        }
        for (j, o) in h.o.iter().enumerate() {
            let rong = b.rong.get(j).map(|&w| twips_cm(w)).unwrap_or(0);
            let _ = write!(x, r#"<w:tc><w:tcPr><w:tcW w:w="{rong}" w:type="dxa"/></w:tcPr>"#);
            if o.is_empty() {
                ghi_doan(x, &Doan::default());
            }
            for d in o {
                ghi_doan(x, d);
            }
            x.push_str("</w:tc>");
        }
        x.push_str("</w:tr>");
    }
    x.push_str("</w:tbl>");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn don_vi_khop_python_docx() {
        // các giá trị đo từ file do python-docx sinh ra
        assert_eq!(twips_cm(6.5), 3685);
        assert_eq!(twips_cm(2.1), 1191);
        assert_eq!(twips_cm(1.27), 720);
        assert_eq!(twips_cm(21.0), 11906);
        assert_eq!(twips_cm_567(16.6), 9412);
        assert_eq!(twips_cm_567(-0.3), -170);
        assert_eq!(twips_pt(6.0), 120);
        assert_eq!(twips_pt(1.0), 20);
        assert_eq!(twips_pt(1.5), 30);
    }

    #[test]
    fn ghi_chu_dac_biet() {
        let mut x = String::new();
        ghi_doan_chu(&mut x, &DoanChu::moi(" A & B\nC", 14.0, true, false));
        assert!(x.contains(r#"<w:t xml:space="preserve"> A &amp; B</w:t><w:br/><w:t>C</w:t>"#), "{x}");
        assert!(x.contains(r#"<w:b/><w:i w:val="0"/><w:sz w:val="28"/>"#));
    }
}
