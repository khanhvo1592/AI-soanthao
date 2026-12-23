//! Dựng ví dụ bằng bộ sinh Rust rồi rà soát; văn bản mẫu phải không còn lỗi thể thức máy bắt được.

use std::path::PathBuf;

use vanban_core::{HoSoCoQuan, Spec, VanBanDay};

fn vi_du() -> Vec<(String, VanBanDay)> {
    let thu_muc = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.claude/skills/soan-van-ban-so/vi-du");
    let mut ds: Vec<_> = std::fs::read_dir(thu_muc)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| {
            let ten = p.file_stem().unwrap().to_string_lossy().into_owned();
            (ten, VanBanDay::tu_spec(Spec::doc_file(&p).unwrap(), &HoSoCoQuan::mau()).unwrap())
        })
        .collect();
    ds.sort_by(|a, b| a.0.cmp(&b.0));
    ds
}

#[test]
fn vi_du_khong_loi_the_thuc() {
    let tam = std::env::temp_dir().join("vanban-kiemtra-vi-du");
    std::fs::create_dir_all(&tam).unwrap();
    for (ten, vb) in vi_du() {
        let ra = tam.join(format!("{ten}.docx"));
        vanban_docx::ghi_file(&vb, &ra).unwrap_or_else(|e| panic!("{ten}: {e}"));
        let kq = vanban_kiemtra::kiem_tra_file(&ra).unwrap_or_else(|e| panic!("{ten}: {e}"));
        assert!(kq.loi.is_empty(), "{ten}: {:?}", kq.loi);
        let full = vanban_kiemtra::doc_file(&ra).unwrap().van_ban_day_du();
        assert!(full.contains("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM"), "{ten}");
    }
}
