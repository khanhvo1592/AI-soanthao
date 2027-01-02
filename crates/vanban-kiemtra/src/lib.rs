//! Đọc file Word (.docx) và rà soát thể thức NĐ 30/2020/NĐ-CP.
//!
//! Chuyển từ `kiem_tra.py`; đọc OOXML bằng zip + XML, không phụ thuộc Python.

mod docx;
mod kiem_tra;
mod loi;
mod so_sanh;
mod phu_luc;
mod vien_dan;
mod xml;

pub use docx::{doc_file, CanLe, DoanChu, DoanVan, TaiLieu};
pub use kiem_tra::{kiem_tra_file, kiem_tra_tai_lieu, KetQuaKiemTra};
pub use loi::LoiKiemTra;
pub use so_sanh::{
    dong_tu_docx, dong_tu_file, dong_tu_spec, so_sanh, DongVanBan, KetQuaSoSanh, LoaiThayDoi, ManhTu, MucSoSanh,
};
