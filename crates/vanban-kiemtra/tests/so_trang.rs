//! Dựng văn bản với các cách đánh số trang rồi rà lại bằng bộ kiểm tra.

use vanban_core::{HoSoCoQuan, Spec, VanBanDay};

/// Các dòng kết quả nói về số trang.
fn ra(ten: &str, so_trang: &str) -> Vec<String> {
    let json = format!(
        r#"{{"noi_dung":["Theo Phụ lục kèm theo./."],"phu_luc":[{{"ten":"Danh sách","noi_dung":["Một."]}}],"cau_hinh":{{"so_trang":{so_trang}}}}}"#
    );
    let vb = VanBanDay::tu_spec(Spec::tu_json(&json).unwrap(), &HoSoCoQuan::mau()).unwrap();
    let p = std::env::temp_dir().join(format!("stvb-so-trang-{ten}-{}.docx", std::process::id()));
    vanban_docx::ghi_file(&vb, &p).unwrap();
    let kq = vanban_kiemtra::kiem_tra_file(&p).unwrap();
    std::fs::remove_file(&p).unwrap();
    kq.dong().into_iter().filter(|d| d.contains("ố trang") || d.contains("Trang 1")).collect()
}

#[test]
fn mac_dinh_dung_quy_dinh() {
    assert_eq!(ra("mac-dinh", "{}"), ["[ĐẠT] Đánh số trang đúng quy định (giữa, lề trên, ẩn ở trang 1)"]);
}

#[test]
fn neu_tung_diem_khac_quy_dinh() {
    let dong = ra("khac", r#"{"vi_tri":"duoi","can_le":"phai","co_chu":11,"bat_dau":3,"trang_dau":true,"phu_luc_rieng":false}"#);
    for chu in ["chân trang", "không canh giữa", "cỡ 11", "Trang 1 không được hiện", "bắt đầu từ 3", "phụ lục phải đánh riêng"] {
        assert!(dong.iter().any(|d| d.starts_with("[CẢNH BÁO]") && d.contains(chu)), "thiếu {chu}: {dong:#?}");
    }
    assert!(!dong.iter().any(|d| d.starts_with("[ĐẠT]")), "{dong:#?}");
}

#[test]
fn khong_danh_so() {
    let dong = ra("khong", r#"{"hien":false}"#);
    assert!(dong[0].contains("Chưa đánh số trang"), "{dong:#?}");
}
