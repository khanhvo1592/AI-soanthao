//! Đường dẫn dữ liệu, kho văn phong và trợ lý AI soạn văn bản hành chính.

mod ai;
mod duong_dan;
mod kho;
mod loi;

pub use ai::{ghi_quy_uoc, ra_soat, soan, sua_doan};
pub use duong_dan::DuongDan;
pub use kho::{chon_vi_du, hoc, tach, MauVanBan};
pub use loi::LoiAi;
