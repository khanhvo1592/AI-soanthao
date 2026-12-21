use std::path::PathBuf;

/// Lỗi khi đọc hồ sơ cơ quan hoặc spec văn bản.
#[derive(Debug, thiserror::Error)]
pub enum Loi {
    #[error("không đọc được file {duong_dan}: {nguon}")]
    DocFile { duong_dan: PathBuf, nguon: std::io::Error },

    #[error("JSON không hợp lệ ({vi_tri}): {nguon}")]
    Json { vi_tri: String, nguon: serde_json::Error },

    #[error("spec không hợp lệ: {0}")]
    Spec(String),
}
