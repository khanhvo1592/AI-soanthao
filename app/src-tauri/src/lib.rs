//! Ứng dụng Tauri: giao diện HTML gọi lệnh Rust thay cho máy chủ Python cũ.

mod may;

use std::sync::Arc;

use serde_json::Value;
use tauri::State;

use may::May;

pub struct TrangThai {
    may: Arc<May>,
}

/// Chạy ở luồng riêng: gọi Word, AI mất nhiều giây, không được giữ luồng vẽ cửa sổ.
#[tauri::command]
async fn goi_api(url: String, body: Option<Value>, state: State<'_, TrangThai>) -> Result<Value, String> {
    let may = Arc::clone(&state.may);
    tauri::async_runtime::spawn_blocking(move || may.goi(&url, body)).await.map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let may = May::moi().unwrap_or_else(|e| panic!("Không khởi tạo được ứng dụng: {e}"));
    tauri::Builder::default()
        .manage(TrangThai { may: Arc::new(may) })
        .invoke_handler(tauri::generate_handler![goi_api])
        .build(tauri::generate_context!())
        .expect("lỗi khi chạy ứng dụng Tauri")
        .run(|_, su_kien| {
            if let tauri::RunEvent::Exit = su_kien {
                vanban_word::cho_word_dong(); // không bỏ lại Word chạy ngầm
            }
        });
}
