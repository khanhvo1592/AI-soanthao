//! Đọc file .docx: khổ giấy, lề, đoạn văn, đoạn chữ, đầu trang.

use std::io::{Cursor, Read};
use std::path::Path;

use zip::ZipArchive;

use crate::loi::LoiKiemTra;
use crate::xml::{bat_tat, doc_cay, Nut};

const EMU_MOI_TWIP: f64 = 635.0;
const EMU_MOI_CM: f64 = 360_000.0;

/// Căn lề đoạn, khớp giá trị python-docx.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanLe {
    Trai,
    Giua,
    Phai,
    DeuHaiBen,
}

/// Một đoạn chữ trong đoạn văn.
#[derive(Debug, Clone)]
pub struct DoanChu {
    pub chu: String,
    pub phong: Option<String>,
    pub co: Option<f64>,
    pub dam: Option<bool>,
    pub nghieng: Option<bool>,
}

/// Một đoạn văn đã đọc từ .docx.
#[derive(Debug, Clone)]
pub struct DoanVan {
    pub chu: String,
    pub can_le: Option<CanLe>,
    pub runs: Vec<DoanChu>,
    pub thut_dau_dong_cm: Option<f64>,
    /// Giãn dòng dạng bội số (1.0 = đơn); `None` nếu không phải bội số.
    pub gian_dong: Option<f64>,
    pub kieu: Option<String>,
}

/// Một phần (section) của tài liệu: khổ giấy, lề (cm) và số trang bắt đầu.
#[derive(Debug, Clone, PartialEq)]
pub struct PhanTaiLieu {
    pub rong_cm: f64,
    pub cao_cm: f64,
    pub le_tren: f64,
    pub le_duoi: f64,
    pub le_trai: f64,
    pub le_phai: f64,
    pub so_trang_bat_dau: Option<u32>,
}

/// Tài liệu Word đã đọc đủ để rà thể thức và lập chỉ mục kho mẫu.
#[derive(Debug, Clone)]
pub struct TaiLieu {
    pub rong_cm: f64,
    pub cao_cm: f64,
    pub le_tren: f64,
    pub le_duoi: f64,
    pub le_trai: f64,
    pub le_phai: f64,
    /// Mọi phần theo thứ tự; các trường khổ giấy, lề ở trên là của phần đầu.
    pub cac_phan: Vec<PhanTaiLieu>,
    pub trang_dau_rieng: bool,
    pub dau_trang_co_so: bool,
    pub phong_normal: Option<String>,
    pub co_normal: Option<f64>,
    pub kieu_doan: Vec<KieuDoan>,
    /// Đoạn trong bảng, theo thứ tự bảng → hàng → ô (như python-docx `text_all`).
    pub doan_bang: Vec<DoanVan>,
    /// Đoạn thân văn bản (`doc.paragraphs`).
    pub doan_than: Vec<DoanVan>,
    /// Đoạn theo đúng thứ tự trong thân tài liệu (đoạn rồi bảng).
    pub thu_tu: Vec<DoanVan>,
    /// Ô bảng dạng chữ (mỗi ô là các đoạn nối bằng xuống dòng), dùng cho kho mẫu.
    pub o_bang: Vec<String>,
}

impl TaiLieu {
    /// Đoạn bảng rồi đoạn thân, như `text_all` của bản Python.
    pub fn moi_doan(&self) -> impl Iterator<Item = &DoanVan> {
        self.doan_bang.iter().chain(self.doan_than.iter())
    }

    pub fn van_ban_day_du(&self) -> String {
        self.moi_doan().map(|d| d.chu.as_str()).collect::<Vec<_>>().join("\n")
    }
}

fn lam_tron(x: f64, chu_so: i32) -> f64 {
    let m = 10f64.powi(chu_so);
    (x * m).round_ties_even() / m
}

fn twips_sang_cm(twips: f64) -> f64 {
    twips * EMU_MOI_TWIP / EMU_MOI_CM
}

fn doc_so(s: Option<&str>) -> Option<f64> {
    s.and_then(|x| x.parse().ok())
}

fn doc_zip(duong_dan: &Path) -> Result<ZipArchive<Cursor<Vec<u8>>>, LoiKiemTra> {
    let byte = std::fs::read(duong_dan).map_err(|e| LoiKiemTra::DocFile { duong_dan: duong_dan.to_path_buf(), nguon: e })?;
    ZipArchive::new(Cursor::new(byte)).map_err(LoiKiemTra::from)
}

fn doc_phan(zip: &mut ZipArchive<Cursor<Vec<u8>>>, ten: &str) -> Result<Option<String>, LoiKiemTra> {
    match zip.by_name(ten) {
        Ok(mut f) => {
            let mut s = String::new();
            f.read_to_string(&mut s).map_err(|e| LoiKiemTra::Docx(format!("không đọc được {ten}: {e}")))?;
            Ok(Some(s))
        }
        Err(zip::result::ZipError::FileNotFound) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn chu_trong(n: &Nut) -> String {
    let mut s = n.chu.clone();
    for c in &n.con {
        match c.ten.as_str() {
            "t" | "delText" | "instrText" => s.push_str(&chu_trong(c)),
            "tab" => s.push('\t'),
            "br" | "cr" => s.push('\n'),
            "r" | "hyperlink" | "ins" | "smartTag" | "sdt" | "sdtContent" | "fldSimple" => s.push_str(&chu_trong(c)),
            _ => {}
        }
    }
    s
}

fn phong_tu_rpr(rpr: Option<&Nut>) -> Option<String> {
    let f = rpr?.con_dau("rFonts")?;
    f.thuoc_tinh("ascii").or_else(|| f.thuoc_tinh("hAnsi")).or_else(|| f.thuoc_tinh("cs")).map(str::to_string)
}

fn co_tu_rpr(rpr: Option<&Nut>) -> Option<f64> {
    doc_so(rpr?.con_dau("sz")?.thuoc_tinh("val")).map(|sz| sz / 2.0)
}

fn doc_run(r: &Nut) -> DoanChu {
    let rpr = r.con_dau("rPr");
    DoanChu {
        chu: chu_trong(r),
        phong: phong_tu_rpr(rpr),
        co: co_tu_rpr(rpr),
        dam: bat_tat(rpr, "b"),
        nghieng: bat_tat(rpr, "i"),
    }
}

fn gom_run(n: &Nut, ra: &mut Vec<DoanChu>) {
    for c in &n.con {
        match c.ten.as_str() {
            "r" => ra.push(doc_run(c)),
            "hyperlink" | "ins" | "smartTag" | "sdt" | "sdtContent" => gom_run(c, ra),
            _ => {}
        }
    }
}

fn can_le(ppr: Option<&Nut>) -> Option<CanLe> {
    match ppr?.con_dau("jc")?.thuoc_tinh("val")? {
        "left" | "start" => Some(CanLe::Trai),
        "center" => Some(CanLe::Giua),
        "right" | "end" => Some(CanLe::Phai),
        "both" | "justify" | "distribute" => Some(CanLe::DeuHaiBen),
        _ => None,
    }
}

fn doc_doan(p: &Nut) -> DoanVan {
    let ppr = p.con_dau("pPr");
    let mut runs = Vec::new();
    gom_run(p, &mut runs);
    let chu: String = runs.iter().map(|r| r.chu.as_str()).collect();
    let thut = ppr.and_then(|pr| pr.con_dau("ind")).and_then(|ind| doc_so(ind.thuoc_tinh("firstLine"))).map(twips_sang_cm);
    let gian = ppr.and_then(|pr| pr.con_dau("spacing")).and_then(|sp| {
        let line = doc_so(sp.thuoc_tinh("line"))?;
        match sp.thuoc_tinh("lineRule") {
            None | Some("auto") => Some(line / 240.0),
            _ => None,
        }
    });
    DoanVan {
        chu,
        can_le: can_le(ppr),
        runs,
        thut_dau_dong_cm: thut,
        gian_dong: gian,
        kieu: ppr.and_then(|pr| pr.con_dau("pStyle")).and_then(|s| s.thuoc_tinh("val")).map(str::to_string),
    }
}

fn duyet_bang(tbl: &Nut, doan: &mut Vec<DoanVan>, o_bang: &mut Vec<String>, thu_tu: &mut Vec<DoanVan>) {
    for tr in tbl.cac_con("tr") {
        for tc in tr.cac_con("tc") {
            let mut chu_o = Vec::new();
            for c in &tc.con {
                match c.ten.as_str() {
                    "p" => {
                        let d = doc_doan(c);
                        if !d.chu.trim().is_empty() {
                            chu_o.push(d.chu.trim().to_string());
                        }
                        thu_tu.push(d.clone());
                        doan.push(d);
                    }
                    "tbl" => duyet_bang(c, doan, o_bang, thu_tu),
                    _ => {}
                }
            }
            if !chu_o.is_empty() {
                let txt = chu_o.join("\n");
                if !o_bang.contains(&txt) {
                    o_bang.push(txt);
                }
            }
        }
    }
}

type KieuDoan = (String, Option<String>, Option<f64>);

struct KieuTaiLieu {
    phong_normal: Option<String>,
    co_normal: Option<f64>,
    kieu_doan: Vec<KieuDoan>,
}

fn doc_styles(xml: &str) -> Result<KieuTaiLieu, LoiKiemTra> {
    let goc = doc_cay(xml)?;
    let mut phong_normal = None;
    let mut co_normal = None;
    let mut kieu = Vec::new();
    if let Some(mac) = goc.con_dau("docDefaults").and_then(|d| d.con_dau("rPrDefault")).and_then(|d| d.con_dau("rPr")) {
        phong_normal = phong_tu_rpr(Some(mac));
        co_normal = co_tu_rpr(Some(mac));
    }
    for st in goc.cac_con("style") {
        let id = st.thuoc_tinh("styleId").unwrap_or("").to_string();
        let rpr = st.con_dau("rPr");
        let phong = phong_tu_rpr(rpr);
        let co = co_tu_rpr(rpr);
        if id == "Normal" || st.thuoc_tinh("default") == Some("1") && st.thuoc_tinh("type") == Some("paragraph") {
            if phong.is_some() {
                phong_normal = phong.clone();
            }
            if co.is_some() {
                co_normal = co;
            }
        }
        kieu.push((id, phong, co));
    }
    Ok(KieuTaiLieu { phong_normal, co_normal, kieu_doan: kieu })
}

fn header_co_page(xml: &str) -> Result<bool, LoiKiemTra> {
    let goc = doc_cay(xml)?;
    let mut ds = Vec::new();
    goc.moi_nut("instrText", &mut ds);
    Ok(ds.iter().any(|n| n.chu.contains("PAGE") || chu_trong(n).contains("PAGE")))
}

/// `sectPr` của từng phần theo thứ tự: các phần giữa nằm trong đoạn cuối của phần, phần cuối nằm ở `body`.
fn tim_sectpr(body: &Nut) -> Vec<&Nut> {
    let giua = body.cac_con("p").filter_map(|p| p.con_dau("pPr")?.con_dau("sectPr"));
    let ds: Vec<_> = giua.chain(body.con_dau("sectPr")).collect();
    if ds.is_empty() { body.tim_sau("sectPr").into_iter().collect() } else { ds }
}

fn doc_phan_trang(sect: Option<&Nut>) -> PhanTaiLieu {
    let pg_sz = sect.and_then(|s| s.con_dau("pgSz"));
    let pg_mar = sect.and_then(|s| s.con_dau("pgMar"));
    let kho = |ten: &str, md: f64| lam_tron(twips_sang_cm(doc_so(pg_sz.and_then(|p| p.thuoc_tinh(ten))).unwrap_or(md)), 1);
    let le = |ten: &str| lam_tron(twips_sang_cm(doc_so(pg_mar.and_then(|p| p.thuoc_tinh(ten))).unwrap_or(0.0)), 2);
    PhanTaiLieu {
        rong_cm: kho("w", 11906.0),
        cao_cm: kho("h", 16838.0),
        le_tren: le("top"),
        le_duoi: le("bottom"),
        le_trai: le("left"),
        le_phai: le("right"),
        so_trang_bat_dau: sect.and_then(|s| s.con_dau("pgNumType")).and_then(|p| p.thuoc_tinh("start")).and_then(|x| x.parse().ok()),
    }
}

/// Đọc file .docx từ đĩa.
pub fn doc_file(duong_dan: &Path) -> Result<TaiLieu, LoiKiemTra> {
    let mut zip = doc_zip(duong_dan)?;
    let document = doc_phan(&mut zip, "word/document.xml")?
        .ok_or_else(|| LoiKiemTra::Docx("thiếu word/document.xml".into()))?;
    let styles = doc_phan(&mut zip, "word/styles.xml")?;
    let header = doc_phan(&mut zip, "word/header1.xml")?;
    let goc = doc_cay(&document)?;
    let body = goc.con_dau("body").ok_or_else(|| LoiKiemTra::Docx("thiếu w:body".into()))?;

    let mut doan_bang = Vec::new();
    let mut doan_than = Vec::new();
    let mut o_bang = Vec::new();
    let mut thu_tu = Vec::new();
    for c in &body.con {
        match c.ten.as_str() {
            "p" => {
                let d = doc_doan(c);
                thu_tu.push(d.clone());
                doan_than.push(d);
            }
            "tbl" => duyet_bang(c, &mut doan_bang, &mut o_bang, &mut thu_tu),
            _ => {}
        }
    }

    let sect = tim_sectpr(body);
    let mut cac_phan: Vec<_> = sect.iter().map(|s| doc_phan_trang(Some(s))).collect();
    if cac_phan.is_empty() {
        cac_phan.push(doc_phan_trang(None));
    }
    let dau = cac_phan[0].clone();
    let kieu = match styles.as_deref() {
        Some(x) => doc_styles(x)?,
        None => KieuTaiLieu { phong_normal: None, co_normal: None, kieu_doan: Vec::new() },
    };
    let dau_trang_co_so = match header.as_deref() {
        Some(x) => header_co_page(x)?,
        None => false,
    };

    Ok(TaiLieu {
        rong_cm: dau.rong_cm,
        cao_cm: dau.cao_cm,
        le_tren: dau.le_tren,
        le_duoi: dau.le_duoi,
        le_trai: dau.le_trai,
        le_phai: dau.le_phai,
        cac_phan,
        trang_dau_rieng: sect.first().and_then(|s| s.con_dau("titlePg")).is_some(),
        dau_trang_co_so,
        phong_normal: kieu.phong_normal,
        co_normal: kieu.co_normal,
        kieu_doan: kieu.kieu_doan,
        doan_bang,
        doan_than,
        thu_tu,
        o_bang,
    })
}

impl TaiLieu {
    /// Cỡ chữ của đoạn: run có chữ đầu tiên có cỡ, rồi kiểu đoạn, rồi Normal.
    pub fn co_chu_doan(&self, d: &DoanVan) -> Option<f64> {
        for r in &d.runs {
            if !r.chu.trim().is_empty() {
                if let Some(c) = r.co {
                    return Some(c);
                }
            }
        }
        if let Some(id) = &d.kieu {
            if let Some((_, _, co)) = self.kieu_doan.iter().find(|(k, _, _)| k == id) {
                if co.is_some() {
                    return *co;
                }
            }
        }
        self.co_normal
    }
}
