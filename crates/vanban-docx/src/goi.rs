//! Đóng gói các phần của file .docx (zip OPC).

use std::fmt::Write as _;
use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::mo_hinh::{ghi_bang, ghi_doan, thoat, twips_cm, PhanTrang, PhanTu, Than, PHONG};
use crate::LoiDocx;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const DAU_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;

/// Thông số trang của một văn bản.
#[derive(Debug, Clone)]
pub struct Trang {
    pub le_tren: f64,
    pub le_duoi: f64,
    pub le_trai: f64,
    pub le_phai: f64,
    /// Khoảng cách đầu trang, chân trang (cm).
    pub dau_trang: f64,
    pub chan_trang: f64,
    /// Cỡ chữ của kiểu Normal.
    pub co_chu: f64,
    /// Cỡ chữ số trang.
    pub co_so_trang: f64,
    pub tieu_de: String,
}

fn ghi_phan(x: &mut String, p: PhanTrang, trang: &Trang) {
    let (rong, cao, huong) = if p.ngang { (29.7, 21.0, r#" w:orient="landscape""#) } else { (21.0, 29.7, "") };
    let _ = write!(
        x,
        r#"<w:sectPr><w:headerReference w:type="default" r:id="rIdHeader1"/><w:pgSz w:w="{}" w:h="{}"{huong}/><w:pgMar w:top="{}" w:right="{}" w:bottom="{}" w:left="{}" w:header="{}" w:footer="{}" w:gutter="0"/>{}<w:cols w:space="720"/>{}<w:docGrid w:linePitch="360"/></w:sectPr>"#,
        twips_cm(rong),
        twips_cm(cao),
        twips_cm(trang.le_tren),
        twips_cm(trang.le_phai),
        twips_cm(trang.le_duoi),
        twips_cm(trang.le_trai),
        twips_cm(trang.dau_trang),
        twips_cm(trang.chan_trang),
        if p.phu_luc && p.trang_dau { r#"<w:pgNumType w:start="1"/>"# } else { "" },
        if p.trang_dau { "<w:titlePg/>" } else { "" },
    );
}

fn document_xml(than: &Than, trang: &Trang) -> String {
    let mut x = String::with_capacity(64 * 1024);
    let _ = write!(x, r#"{DAU_XML}<w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>"#);
    for p in &than.phan_tu {
        match p {
            PhanTu::Doan(d) => ghi_doan(&mut x, d),
            PhanTu::Bang(b) => ghi_bang(&mut x, b),
            PhanTu::HetPhan(p) => {
                x.push_str(r#"<w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="20" w:lineRule="exact"/>"#);
                ghi_phan(&mut x, *p, trang);
                x.push_str("</w:pPr></w:p>");
            }
        }
    }
    ghi_phan(&mut x, than.phan, trang);
    x.push_str("</w:body></w:document>");
    x
}

/// Đầu trang: số trang ở giữa; trang 1 không đánh số (titlePg, không có đầu trang riêng).
fn header_xml(co: f64) -> String {
    let sz = (co * 2.0).round() as i64;
    format!(
        r#"{DAU_XML}<w:hdr xmlns:w="{W}" xmlns:r="{R}"><w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="240" w:lineRule="auto"/><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="{PHONG}" w:hAnsi="{PHONG}" w:eastAsia="{PHONG}" w:cs="{PHONG}"/><w:sz w:val="{sz}"/></w:rPr><w:fldChar w:fldCharType="begin"/><w:instrText xml:space="preserve"> PAGE </w:instrText><w:fldChar w:fldCharType="end"/></w:r></w:p></w:hdr>"#
    )
}

fn styles_xml(co: f64) -> String {
    let sz = (co * 2.0).round() as i64;
    format!(
        r#"{DAU_XML}<w:styles xmlns:w="{W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{PHONG}" w:hAnsi="{PHONG}" w:eastAsia="{PHONG}" w:cs="{PHONG}"/><w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="vi-VN" w:eastAsia="en-US" w:bidi="ar-SA"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="200" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:after="0"/></w:pPr><w:rPr><w:rFonts w:ascii="{PHONG}" w:hAnsi="{PHONG}" w:eastAsia="{PHONG}"/><w:sz w:val="{sz}"/></w:rPr></w:style><w:style w:type="character" w:default="1" w:styleId="DefaultParagraphFont"><w:name w:val="Default Paragraph Font"/><w:uiPriority w:val="1"/><w:semiHidden/><w:unhideWhenUsed/></w:style><w:style w:type="table" w:default="1" w:styleId="TableNormal"><w:name w:val="Normal Table"/><w:uiPriority w:val="99"/><w:semiHidden/><w:unhideWhenUsed/><w:tblPr><w:tblInd w:w="0" w:type="dxa"/><w:tblCellMar><w:top w:w="0" w:type="dxa"/><w:left w:w="108" w:type="dxa"/><w:bottom w:w="0" w:type="dxa"/><w:right w:w="108" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style></w:styles>"#
    )
}

fn settings_xml() -> String {
    format!(
        r#"{DAU_XML}<w:settings xmlns:w="{W}"><w:zoom w:percent="100"/><w:defaultTabStop w:val="720"/><w:characterSpacingControl w:val="doNotCompress"/><w:compat><w:useFELayout/><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="14"/><w:compatSetting w:name="overrideTableStyleFontSizeAndJustification" w:uri="http://schemas.microsoft.com/office/word" w:val="1"/><w:compatSetting w:name="enableOpenTypeFeatures" w:uri="http://schemas.microsoft.com/office/word" w:val="1"/><w:compatSetting w:name="doNotFlipMirrorIndents" w:uri="http://schemas.microsoft.com/office/word" w:val="1"/></w:compat><w:decimalSymbol w:val=","/><w:listSeparator w:val=";"/></w:settings>"#
    )
}

fn core_xml(tieu_de: &str) -> String {
    format!(
        r#"{DAU_XML}<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>{}</dc:title><dc:creator>Soạn Thảo Văn Bản</dc:creator><dc:language>vi-VN</dc:language></cp:coreProperties>"#,
        thoat(tieu_de)
    )
}

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/><Override PartName="/word/header1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"#;

const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/></Relationships>"#;

const DOC_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rIdStyles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rIdSettings" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/><Relationship Id="rIdHeader1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/></Relationships>"#;

/// Ghép các phần thành file .docx (byte).
pub fn dong_goi(than: &Than, trang: &Trang) -> Result<Vec<u8>, LoiDocx> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    // Thời gian cố định để cùng đầu vào cho ra cùng file.
    let tuy_chon = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let cac_phan: [(&str, String); 7] = [
        ("[Content_Types].xml", CONTENT_TYPES.to_string()),
        ("_rels/.rels", RELS.to_string()),
        ("docProps/core.xml", core_xml(&trang.tieu_de)),
        ("word/_rels/document.xml.rels", DOC_RELS.to_string()),
        ("word/document.xml", document_xml(than, trang)),
        ("word/styles.xml", styles_xml(trang.co_chu)),
        ("word/settings.xml", settings_xml()),
    ];
    for (ten, noi_dung) in cac_phan.iter().chain(std::iter::once(&("word/header1.xml", header_xml(trang.co_so_trang)))) {
        zip.start_file(*ten, tuy_chon)?;
        zip.write_all(noi_dung.as_bytes()).map_err(LoiDocx::Ghi)?;
    }
    Ok(zip.finish()?.into_inner())
}
