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
