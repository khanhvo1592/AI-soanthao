//! Kiểm thử với dữ liệu thật của kho: các spec `vi-du/*.json` và hồ sơ `cau-hinh.mau.json`.
//! Kết quả mong đợi lấy từ bản Python (`tao_van_ban.so_ky_hieu`, `ngay_thang`).

use std::path::PathBuf;

use vanban_core::{HoSoCoQuan, Khoi, LoaiVanBan, Spec, VanBanDay};

fn goc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn vi_du(ten: &str) -> Spec {
    let p = goc().join(".claude/skills/soan-van-ban-so/vi-du").join(ten);
    Spec::doc_file(&p).unwrap_or_else(|e| panic!("{ten}: {e}"))
}

/// Hồ sơ giống mặc định cũ của bản Python, để so được với kết quả Python.
fn ho_so_python() -> HoSoCoQuan {
    HoSoCoQuan::tu_json(r#"{"viet_tat_co_quan":"SVHTTDL","dia_danh":"Cần Thơ"}"#).unwrap()
}

#[test]
fn doc_duoc_moi_file_vi_du() {
    let thu_muc = goc().join(".claude/skills/soan-van-ban-so/vi-du");
    let mut dem = 0;
    for f in std::fs::read_dir(thu_muc).unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_some_and(|e| e == "json") {
            let s = Spec::doc_file(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert!(!s.noi_dung.is_empty(), "{}: thiếu nội dung", p.display());
            VanBanDay::tu_spec(s, &HoSoCoQuan::mau()).unwrap();
            dem += 1;
        }
    }
    assert!(dem >= 4, "chỉ thấy {dem} file ví dụ");
}

#[test]
fn khop_ket_qua_ban_python() {
    let hs = ho_so_python();
    let ca = [
        ("cong_van.json", "Số:          /SVHTTDL-TTBCXB", "Cần Thơ, ngày      tháng      năm 2026"),
        ("quyet_dinh.json", "Số:          /QĐ-SVHTTDL", "Cần Thơ, ngày      tháng      năm 2026"),
        ("to_trinh.json", "Số:          /TTr-SVHTTDL", "Cần Thơ, ngày 05 tháng 01 năm 2026"),
    ];
    for (ten, so, ngay) in ca {
        let vb = VanBanDay::tu_spec(vi_du(ten), &hs).unwrap();
        assert_eq!(vb.so_ky_hieu, so, "{ten}");
        assert_eq!(vb.dia_danh_ngay_thang, ngay, "{ten}");
    }
}

#[test]
fn cau_truc_vi_du() {
    let qd = vi_du("quyet_dinh.json");
    assert_eq!(qd.loai, LoaiVanBan::QuyetDinh);

    let tt = vi_du("to_trinh.json");
    assert!(tt.noi_dung.iter().any(|k| matches!(k, Khoi::Bang(b) if b.bang.len() == 5)));

    let kl = vi_du("ket_luan_giam_dinh.json");
    assert!(kl.loai.la_giam_dinh());
    assert_eq!(kl.thanh_vien.as_deref().map(<[String]>::len), Some(2));

    let cv = VanBanDay::tu_spec(vi_du("cong_van.json"), &HoSoCoQuan::mau()).unwrap();
    assert_eq!(cv.kinh_gui.len(), 2);
    assert_eq!(cv.noi_nhan.last().map(String::as_str), Some("Lưu: VT, TTBCXB."));
    assert_eq!(cv.ky.ho_ten, "Nguyễn Văn A");
}

#[test]
fn ho_so_mau_cong_khai_trung_mac_dinh() {
    let p = goc().join("cau-hinh.mau.json");
    assert_eq!(HoSoCoQuan::doc_file(&p).unwrap(), HoSoCoQuan::mau());
}

#[test]
fn ho_so_truong_rong_giu_mau() {
    let hs = HoSoCoQuan::tu_json(r#"{"dia_danh":"", "ten_day_du": null, "khoa_la": 1, "co_quan":["SỞ Z"]}"#).unwrap();
    assert_eq!(hs.dia_danh, "X");
    assert_eq!(hs.ten_day_du, "Sở Y tỉnh X");
    assert_eq!(hs.co_quan, vec!["SỞ Z"]);
}

#[test]
fn loai_sai_bi_tu_choi() {
    assert!(Spec::tu_json(r#"{"loai":"thu_tay"}"#).is_err());
}

#[test]
fn giu_khoa_la() {
    let s = Spec::tu_json(r#"{"_lw": 7.0, "khoa_moi": "x"}"#).unwrap();
    assert_eq!(s.khac.get("khoa_moi").and_then(|v| v.as_str()), Some("x"));
    let lai: Spec = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
    assert_eq!(lai, s);
}
