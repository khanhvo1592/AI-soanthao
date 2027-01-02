//! Sinh file Word (.docx) đúng thể thức NĐ 30/2020/NĐ-CP.
//!
//! Chuyển từ `tao_van_ban.py`; tự ghi WordprocessingML để kiểm soát từng chi tiết
//! (lề, khoảng cách, đường kẻ, bảng không viền) và cho kết quả khớp bản Python.
//!
//! ```no_run
//! use vanban_core::{HoSoCoQuan, Spec, VanBanDay};
//! let ho_so = HoSoCoQuan::mau();
//! let vb = VanBanDay::tu_spec(Spec::doc_file("cong_van.json".as_ref())?, &ho_so)?;
//! vanban_docx::ghi_file(&vb, "cong_van.docx".as_ref())?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod giam_dinh;
mod goi;
pub mod mo_hinh;
mod van_ban;

use std::path::Path;

use mo_hinh::{CanLe, Doan, DoanChu, GianDong};
use vanban_core::the_thuc::tach_dinh_dang;
use vanban_core::VanBanDay;

#[derive(Debug, thiserror::Error)]
pub enum LoiDocx {
    #[error("lỗi đóng gói docx: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("lỗi ghi: {0}")]
    Ghi(std::io::Error),
    #[error("không ghi được file {duong_dan}: {nguon}")]
    GhiFile { duong_dan: std::path::PathBuf, nguon: std::io::Error },
}

/// Dựng văn bản, trả về nội dung file .docx.
pub fn tao_docx(vb: &VanBanDay) -> Result<Vec<u8>, LoiDocx> {
    let (mut than, trang) = if vb.loai.la_giam_dinh() { giam_dinh::dung(vb) } else { van_ban::dung(vb) };
    van_ban::phu_luc(&mut than, vb);
    goi::dong_goi(&than, &trang)
}

/// Dựng và ghi ra file.
pub fn ghi_file(vb: &VanBanDay, duong_dan: &Path) -> Result<(), LoiDocx> {
    let byte = tao_docx(vb)?;
    std::fs::write(duong_dan, byte).map_err(|e| LoiDocx::GhiFile { duong_dan: duong_dan.to_path_buf(), nguon: e })
}

// ---------------- tiện ích dựng đoạn (tương ứng `para`, `hline` của bản Python) ----------------

/// Định dạng đoạn; các trường còn lại giữ mặc định (cách 0, giãn dòng đơn).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Kieu {
    pub can_le: Option<CanLe>,
    pub truoc: f64,
    pub sau: f64,
    pub gian_dong: Option<f64>,
    pub thut: Option<f64>,
    pub giu: bool,
}

impl Kieu {
    pub fn can(c: CanLe) -> Self {
        Self { can_le: Some(c), ..Self::default() }
    }
    pub fn truoc(mut self, pt: f64) -> Self {
        self.truoc = pt;
        self
    }
    pub fn sau(mut self, pt: f64) -> Self {
        self.sau = pt;
        self
    }
    pub fn giu(mut self) -> Self {
        self.giu = true;
        self
    }
    pub fn gian(mut self, g: f64) -> Self {
        self.gian_dong = Some(g);
        self
    }
    pub fn thut(mut self, cm: f64) -> Self {
        self.thut = Some(cm);
        self
    }

    fn doan(&self) -> Doan {
        Doan {
            can_le: self.can_le,
            truoc: self.truoc,
            sau: self.sau,
            gian_dong: GianDong::BoiSo(self.gian_dong.unwrap_or(1.0)),
            thut_dau_dong: self.thut,
            giu_voi_sau: self.giu,
            ..Doan::default()
        }
    }
}

/// Đoạn có chữ, hỗ trợ `**đậm**`, `*nghiêng*` trong dòng (như `para` + `add_rich`).
pub(crate) fn para(chu: &str, co: f64, dam: bool, nghieng: bool, k: Kieu) -> Doan {
    let mut d = k.doan();
    if !chu.is_empty() {
        for p in tach_dinh_dang(chu) {
            if !p.chu.is_empty() {
                d.chu.push(DoanChu::moi(p.chu, co, dam || p.dam, nghieng || p.nghieng));
            }
        }
    }
    d
}

/// Đoạn rỗng (không có đoạn chữ, chiều cao theo cỡ chữ Normal).
pub(crate) fn doan_rong(k: Kieu) -> Doan {
    k.doan()
}

/// Đoạn chữ đậm gạch chân (dòng `!! `), không xử lý định dạng trong dòng.
pub(crate) fn doan_nhan_manh(chu: &str, co: f64, k: Kieu) -> Doan {
    let mut d = k.doan();
    d.chu.push(DoanChu { chu: chu.to_string(), co, dam: Some(true), nghieng: None, gach_chan: true });
    d
}

/// Đường kẻ ngang mảnh căn giữa trong khoảng rộng `rong_o` (cm).
pub(crate) fn duong_ke(dai: f64, rong_o: f64, truoc: f64) -> Doan {
    let ben = ((rong_o - dai) / 2.0).max(0.0);
    Doan {
        truoc,
        gian_dong: GianDong::ChinhXac(1.0),
        le_trai: Some(ben),
        le_phai: Some(ben),
        vien_duoi: true,
        chu: vec![DoanChu { chu: String::new(), co: 1.0, dam: None, nghieng: None, gach_chan: false }],
        ..Doan::default()
    }
}
