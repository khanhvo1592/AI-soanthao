//! Lõi dữ liệu của ứng dụng soạn thảo văn bản hành chính.
//!
//! - [`HoSoCoQuan`]: hồ sơ cơ quan (`cau-hinh.json`): tên cơ quan, người ký, các phòng…
//! - [`Spec`]: đặc tả một văn bản (định dạng JSON dùng chung với bản Python cũ).
//! - [`the_thuc`]: các quy tắc thể thức NĐ 30/2020/NĐ-CP không phụ thuộc thư viện Word
//!   (số ký hiệu, địa danh ngày tháng, nơi nhận, cú pháp dòng nội dung).

pub mod hoso;
pub mod loi;
pub mod spec;
pub mod the_thuc;

pub use hoso::{HoSoCoQuan, NguoiKy};
pub use loi::Loi;
pub use spec::{Bang, CanSoTrang, Khoi, LoaiVanBan, MotHoacNhieu, O, PhuLuc, SoTrang, Spec, TrinhBay, ViTriSoTrang};
pub use the_thuc::VanBanDay;
