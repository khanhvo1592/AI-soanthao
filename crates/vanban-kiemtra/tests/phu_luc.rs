//! Dựng văn bản có phụ lục rồi rà lại bằng bộ kiểm tra.

use vanban_core::{HoSoCoQuan, Spec, VanBanDay};

fn ra(ten: &str, json: &str) -> Vec<String> {
    let vb = VanBanDay::tu_spec(Spec::tu_json(json).unwrap(), &HoSoCoQuan::mau()).unwrap();
    let p = std::env::temp_dir().join(format!("stvb-phu-luc-{ten}-{}.docx", std::process::id()));
    vanban_docx::ghi_file(&vb, &p).unwrap();
    let kq = vanban_kiemtra::kiem_tra_file(&p).unwrap();
    std::fs::remove_file(&p).unwrap();
    kq.dong()
}

#[test]
fn phu_luc_dung_the_thuc() {
    let dong = ra(
        "dung",
        r#"{"loai":"ke_hoach","nam":2027,"trich_yeu":"Tập huấn","noi_dung":["Danh sách tại Phụ lục I, Phụ lục II./."],
            "noi_nhan":["Lưu: VT, VP."],"ky":{"quyen_han":"KT. GIÁM ĐỐC","chuc_vu":"PHÓ GIÁM ĐỐC","ho_ten":"Nguyễn Văn A"},
            "phu_luc":[{"ten":"Danh sách","noi_dung":["Một."]},{"ten":"Biểu","ngang":true,"noi_dung":["Hai."]}]}"#,
    );
    assert!(dong.contains(&"[ĐẠT] Phụ lục: 2, đúng cách trình bày".to_string()), "{dong:#?}");
    assert!(!dong.iter().any(|d| d.starts_with("[LỖI]")), "{dong:#?}");
}

#[test]
fn phu_luc_chua_duoc_dan_trong_noi_dung() {
    let dong = ra("thieu", r#"{"noi_dung":["Nội dung./."],"phu_luc":[{"ten":"Danh sách","noi_dung":["Một."]}]}"#);
    assert!(dong.iter().any(|d| d.contains("chưa có chỉ dẫn về Phụ lục")), "{dong:#?}");
}
