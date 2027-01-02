//! Dựng mọi file `vi-du/*.json` và kiểm tra gói .docx sinh ra.
//! (Đối chiếu từng điểm ảnh với bản Python làm bằng MS Word, ngoài `cargo test`.)

use std::io::{Cursor, Read};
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

fn doc_phan(docx: &[u8], ten: &str) -> String {
    let mut z = zip::ZipArchive::new(Cursor::new(docx)).unwrap();
    let mut s = String::new();
    z.by_name(ten).unwrap().read_to_string(&mut s).unwrap();
    s
}

#[test]
fn dung_moi_vi_du() {
    for (ten, vb) in vi_du() {
        let docx = vanban_docx::tao_docx(&vb).unwrap_or_else(|e| panic!("{ten}: {e}"));
        let doc = doc_phan(&docx, "word/document.xml");
        for phan in ["[Content_Types].xml", "word/styles.xml", "word/header1.xml", "docProps/core.xml"] {
            doc_phan(&docx, phan);
        }
        assert!(doc.contains("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM"), "{ten}");
        assert!(doc.contains("<w:titlePg/>"), "{ten}: trang 1 phải không đánh số");
        assert!(doc.contains(r#"w:left="1701""#), "{ten}: lề trái 3 cm");
        if vb.loai.la_giam_dinh() {
            assert!(doc.contains("GIÁM ĐỊNH TẬP THỂ"), "{ten}");
        } else {
            assert!(doc.contains(&vb.so_ky_hieu), "{ten}: thiếu số ký hiệu");
            assert!(doc.contains("Nơi nhận:"), "{ten}");
        }
        assert!(doc.contains(&vb.ky.ho_ten), "{ten}: thiếu người ký");
    }
}

fn dung(json: &str) -> String {
    let vb = VanBanDay::tu_spec(Spec::tu_json(json).unwrap(), &HoSoCoQuan::mau()).unwrap();
    doc_phan(&vanban_docx::tao_docx(&vb).unwrap(), "word/document.xml")
}

/// Các phần theo thứ tự: (ngang, đánh số lại từ 1, ẩn số trang đầu).
fn cac_phan(doc: &str) -> Vec<(bool, bool, bool)> {
    doc.split("<w:sectPr>")
        .skip(1)
        .map(|s| s.split("</w:sectPr>").next().unwrap())
        .map(|s| (s.contains("landscape"), s.contains(r#"w:start="1""#), s.contains("titlePg")))
        .collect()
}

#[test]
fn bang_ngang_nam_tren_trang_ngang_rieng() {
    let doc = dung(r###"{"noi_dung":["Mở đầu.","## 1. Số liệu",{"bang":[["A","B"],["1","2"]],"do_rong":[4,12],"ngang":true},"Kết thúc./."]}"###);
    assert_eq!(cac_phan(&doc), [(false, false, true), (true, false, false), (false, false, false)]);
    // đề mục đi cùng bảng, cột giãn kín 24,7 cm
    let giua = doc.split("</w:sectPr>").nth(1).unwrap();
    assert!(giua.contains("1. Số liệu") && !giua.contains("Mở đầu"));
    assert!(giua.contains("<w:tblHeader/>"));
    assert!(giua.contains(r#"<w:tcW w:w="3501""#) && giua.contains(r#"<w:tcW w:w="10502""#), "{giua}");
}

#[test]
fn chu_ky_khong_dung_le_sau_bang_ngang() {
    let doc = dung(r#"{"noi_dung":["Mở đầu.",{"bang":[["A"],["1"]],"ngang":true}]}"#);
    assert_eq!(cac_phan(&doc), [(false, false, true), (true, false, false)]);
}

#[test]
fn phu_luc_danh_so_trang_rieng() {
    let doc = dung(
        r#"{"loai":"ke_hoach","nam":2027,"noi_dung":["Theo Phụ lục kèm theo./."],"phu_luc":[
            {"ten":"Danh sách lớp","noi_dung":["Nội dung một.",{"bang":[["A"],["1"]],"ngang":true}]},
            {"ten":"Biểu tổng hợp","ngang":true,"noi_dung":[{"bang":[["A"],["1"]]}]}]}"#,
    );
    assert_eq!(cac_phan(&doc), [(false, false, true), (false, true, true), (true, false, false), (true, true, true)]);
    for chu in ["Phụ lục I<", "Phụ lục II<", "DANH SÁCH LỚP", "(Kèm theo Kế hoạch số …/KH-SY ngày … tháng … năm 2027 của Sở Y tỉnh X)"] {
        assert!(doc.contains(chu), "thiếu {chu}");
    }
    assert!(doc.find("Nơi nhận:").unwrap() < doc.find("Phụ lục I<").unwrap());
}

fn dung_goi(so_trang: &str) -> Vec<u8> {
    let json = format!(r#"{{"noi_dung":["Theo Phụ lục kèm theo./."],"phu_luc":[{{"ten":"Danh sách","noi_dung":["Một."]}}],"cau_hinh":{{"so_trang":{so_trang}}}}}"#);
    vanban_docx::tao_docx(&VanBanDay::tu_spec(Spec::tu_json(&json).unwrap(), &HoSoCoQuan::mau()).unwrap()).unwrap()
}

fn co_phan(docx: &[u8], ten: &str) -> bool {
    zip::ZipArchive::new(Cursor::new(docx)).unwrap().by_name(ten).is_ok()
}

#[test]
fn so_trang_o_chan_trang_can_phai() {
    let goi = dung_goi(r#"{"vi_tri":"duoi","can_le":"phai","co_chu":14,"bat_dau":5}"#);
    let chan = doc_phan(&goi, "word/footer1.xml");
    assert!(chan.contains("<w:ftr ") && chan.contains(r#"<w:jc w:val="right"/>"#) && chan.contains(r#"<w:sz w:val="28"/>"#), "{chan}");
    assert!(!co_phan(&goi, "word/header1.xml"));
    assert!(doc_phan(&goi, "[Content_Types].xml").contains("/word/footer1.xml"));
    assert!(doc_phan(&goi, "word/_rels/document.xml.rels").contains(r#"Target="footer1.xml""#));
    let doc = doc_phan(&goi, "word/document.xml");
    assert_eq!(doc.matches(r#"<w:footerReference w:type="default" r:id="rIdFooter1"/>"#).count(), 2);
    assert!(doc.contains(r#"w:start="5""#) && doc.contains(r#"w:start="1""#));
}

#[test]
fn khong_danh_so_trang() {
    let goi = dung_goi(r#"{"hien":false}"#);
    assert!(!co_phan(&goi, "word/header1.xml") && !co_phan(&goi, "word/footer1.xml"));
    assert!(!doc_phan(&goi, "word/document.xml").contains("Reference"));
    assert!(!doc_phan(&goi, "word/_rels/document.xml.rels").contains("eader"));
}

#[test]
fn so_trang_hien_trang_dau_va_chay_tiep_sang_phu_luc() {
    let doc = |st: &str| doc_phan(&dung_goi(st), "word/document.xml");
    assert_eq!(cac_phan(&doc(r#"{"trang_dau":true}"#)), [(false, false, false), (false, true, false)]);
    assert_eq!(cac_phan(&doc(r#"{"phu_luc_rieng":false}"#)), [(false, false, true), (false, false, false)]);
}

#[test]
fn cung_dau_vao_cung_ket_qua() {
    for (ten, vb) in vi_du() {
        assert_eq!(vanban_docx::tao_docx(&vb).unwrap(), vanban_docx::tao_docx(&vb).unwrap(), "{ten}");
    }
}

#[test]
fn quyet_dinh_co_tham_quyen_va_dieu_dam() {
    let (_, vb) = vi_du().into_iter().find(|(t, _)| t == "quyet_dinh").unwrap();
    let doc = doc_phan(&vanban_docx::tao_docx(&vb).unwrap(), "word/document.xml");
    // spec ví dụ tự ghi dòng thẩm quyền, spec thắng hồ sơ
    assert!(doc.contains("GIÁM ĐỐC SỞ VĂN HÓA, THỂ THAO VÀ DU LỊCH"));
    assert!(doc.contains("QUYẾT ĐỊNH:"));
    assert!(doc.contains(r#"<w:b/><w:i w:val="0"/><w:sz w:val="28"/></w:rPr><w:t>Điều 1.</w:t>"#));
}
