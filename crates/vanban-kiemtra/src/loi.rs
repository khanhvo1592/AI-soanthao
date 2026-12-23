use std::path::PathBuf;

/// Lỗi khi đọc hoặc rà soát file .docx.
#[derive(Debug, thiserror::Error)]
pub enum LoiKiemTra {
    #[error("không đọc được file {duong_dan}: {nguon}")]
    DocFile { duong_dan: PathBuf, nguon: std::io::Error },

    #[error("file .docx không hợp lệ: {0}")]
    Docx(String),

    #[error("lỗi zip: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("XML không hợp lệ: {0}")]
    Xml(String),
}
