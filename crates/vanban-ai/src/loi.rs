/// Lỗi khi gọi AI hoặc làm việc với kho văn phong.
#[derive(Debug, thiserror::Error)]
pub enum LoiAi {
    #[error("{0}")]
    ThongBao(String),

    #[error(transparent)]
    Core(#[from] vanban_core::Loi),

    #[error(transparent)]
    KiemTra(#[from] vanban_kiemtra::LoiKiemTra),

    #[error(transparent)]
    Word(#[from] vanban_word::LoiWord),

    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("vào/ra: {0}")]
    Io(#[from] std::io::Error),
}
