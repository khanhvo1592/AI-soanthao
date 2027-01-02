//! Gọi Microsoft Word trên Windows để xuất PDF, chuyển .doc → .docx và dựng ảnh trang.

use std::path::{Path, PathBuf};

/// Lỗi khi gọi Word hoặc dựng ảnh xem trước.
#[derive(Debug, thiserror::Error)]
pub enum LoiWord {
    #[error("{0}")]
    ThongBao(String),
    #[error("không đọc/ghi được {duong_dan}: {nguon}")]
    Io { duong_dan: PathBuf, nguon: std::io::Error },
}

/// Kết quả xem trước: PDF và ảnh PNG từng trang.
#[derive(Debug, Clone)]
pub struct KetQuaXemTruoc {
    pub pdf: PathBuf,
    pub trang: Vec<PathBuf>,
}

/// Xuất `nguon` (.docx/.doc) sang `dich` với FileFormat Word (16 = docx, 17 = PDF).
/// Trả về ngay khi file đọc được; Word đóng tiếp ở luồng nền (xem [`cho_word_dong`]).
pub fn xuat_word(nguon: &Path, dich: &Path, dinh_dang: i32) -> Result<(), LoiWord> {
    #[cfg(windows)]
    {
        windows_impl::xuat_word(nguon, dich, dinh_dang)
    }
    #[cfg(not(windows))]
    {
        let _ = (nguon, dich, dinh_dang);
        Err(LoiWord::ThongBao("Xem trước bằng MS Word chỉ hỗ trợ Windows".into()))
    }
}

/// Đợi bản Word chạy ngầm gần nhất đóng hẳn; gọi trước khi chương trình kết thúc.
pub fn cho_word_dong() {
    #[cfg(windows)]
    windows_impl::cho_word_dong();
}

/// Chuyển .doc sang .docx cạnh file gốc (bỏ qua nếu .docx đã có).
pub fn sang_docx(nguon: &Path) -> Result<PathBuf, LoiWord> {
    let dich = nguon.with_extension("docx");
    if dich.exists() {
        return Ok(dich);
    }
    xuat_word(nguon, &dich, 16)?;
    Ok(dich)
}

/// Xuất PDF bằng Word rồi dựng PNG từng trang vào `thu_muc`.
pub fn xem_truoc(nguon: &Path, thu_muc: &Path, dpi: u32) -> Result<KetQuaXemTruoc, LoiWord> {
    std::fs::create_dir_all(thu_muc).map_err(|e| LoiWord::Io { duong_dan: thu_muc.to_path_buf(), nguon: e })?;
    let ten = nguon.file_stem().and_then(|s| s.to_str()).unwrap_or("van-ban");
    let pdf = thu_muc.join(format!("{ten}.pdf"));
    xuat_word(nguon, &pdf, 17)?;
    let trang = pdf_sang_png(&pdf, thu_muc, ten, dpi)?;
    Ok(KetQuaXemTruoc { pdf, trang })
}

/// Dựng PNG từng trang từ PDF (Windows.Data.Pdf).
pub fn pdf_sang_png(pdf: &Path, thu_muc: &Path, ten: &str, dpi: u32) -> Result<Vec<PathBuf>, LoiWord> {
    #[cfg(windows)]
    {
        windows_impl::pdf_sang_png(pdf, thu_muc, ten, dpi)
    }
    #[cfg(not(windows))]
    {
        let _ = (pdf, thu_muc, ten, dpi);
        Err(LoiWord::ThongBao("Dựng ảnh PDF chỉ hỗ trợ Windows".into()))
    }
}

/// Mở file bằng ứng dụng mặc định của Windows.
pub fn mo_bang_he_thong(duong_dan: &Path) -> Result<(), LoiWord> {
    #[cfg(windows)]
    {
        windows_impl::mo_bang_he_thong(duong_dan)
    }
    #[cfg(not(windows))]
    {
        let _ = duong_dan;
        Err(LoiWord::ThongBao("Chỉ hỗ trợ Windows".into()))
    }
}

/// Hộp thoại chọn thư mục; trả về chuỗi rỗng nếu người dùng hủy.
pub fn chon_thu_muc(tieu_de: &str) -> Result<String, LoiWord> {
    #[cfg(windows)]
    {
        windows_impl::chon_thu_muc(tieu_de)
    }
    #[cfg(not(windows))]
    {
        let _ = tieu_de;
        Ok(String::new())
    }
}

#[cfg(windows)]
mod windows_impl;
