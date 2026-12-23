//! Ứng dụng Tauri: giao diện HTML gọi lệnh Rust thay cho máy chủ Python cũ.

mod may;

use std::sync::Mutex;

use serde_json::Value;
use tauri::State;

use may::May;

pub struct TrangThai {
    may: Mutex<May>,
}

#[tauri::command]
fn goi_api(url: String, body: Option<Value>, state: State<TrangThai>) -> Result<Value, String> {
    let mut may = state.may.lock().map_err(|e| e.to_string())?;
    may.goi(&url, body).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let may = May::moi().unwrap_or_else(|e| panic!("Không khởi tạo được ứng dụng: {e}"));
    tauri::Builder::default()
        .manage(TrangThai { may: Mutex::new(may) })
        .invoke_handler(tauri::generate_handler![goi_api])
        .run(tauri::generate_context!())
        .expect("lỗi khi chạy ứng dụng Tauri");
}
