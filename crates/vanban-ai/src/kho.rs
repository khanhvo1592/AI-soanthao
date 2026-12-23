//! Học văn bản mẫu: tách thành phần và ghi chỉ mục kho văn phong.

use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};

use vanban_kiemtra::doc_file;
use vanban_word::sang_docx;

use crate::duong_dan::DuongDan;
use crate::loi::LoiAi;

/// Một văn bản mẫu đã tách.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MauVanBan {
    pub file: String,
    pub loai: String,
    #[serde(default)]
    pub so_ky_hieu: String,
    #[serde(default)]
    pub trich_yeu: String,
    #[serde(default)]
    pub kinh_gui: Vec<String>,
    #[serde(default)]
    pub noi_dung: Vec<String>,
    #[serde(default)]
    pub noi_nhan: Vec<String>,
    #[serde(default)]
    pub ky: Vec<String>,
    #[serde(default)]
    pub so_tu: usize,
}

fn ten_loai(ten: &str) -> Option<&'static str> {
    Some(match ten {
        "QUYẾT ĐỊNH" => "quyet_dinh",
        "TỜ TRÌNH" => "to_trinh",
        "KẾ HOẠCH" => "ke_hoach",
        "BÁO CÁO" => "bao_cao",
        "THÔNG BÁO" => "thong_bao",
        "GIẤY MỜI" => "giay_moi",
        "HƯỚNG DẪN" => "huong_dan",
        "BIÊN BẢN" => "bien_ban",
        "CHƯƠNG TRÌNH" => "chuong_trinh",
        "PHƯƠNG ÁN" => "phuong_an",
        "ĐỀ ÁN" => "de_an",
        "QUY CHẾ" => "quy_che",
        _ => return None,
    })
}

fn gon(s: &str) -> String {
    Regex::new(r"\s+").unwrap().replace_all(s, " ").trim().to_string()
}

/// Tách một file .docx thành các thành phần văn bản mẫu.
pub fn tach(path: &Path) -> Result<MauVanBan, LoiAi> {
    let d = doc_file(path)?;
    let mut o = MauVanBan {
        file: path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        loai: "cong_van".into(),
        so_ky_hieu: String::new(),
        trich_yeu: String::new(),
        kinh_gui: Vec::new(),
        noi_dung: Vec::new(),
        noi_nhan: Vec::new(),
        ky: Vec::new(),
        so_tu: 0,
    };
    let ky_re = Regex::new(r"(KT\.|TM\.|TL\.|Q\.|TUQ\.)?\s*(GIÁM ĐỐC|PHÓ GIÁM ĐỐC|CHÁNH)").unwrap();
    let kinh_gui_re = Regex::new(r"^Kính gửi:\s*").unwrap();
    for txt in &d.o_bang {
        let lines: Vec<&str> = txt.split('\n').collect();
        if lines.is_empty() {
            continue;
        }
        if lines[0].starts_with("Số:") {
            o.so_ky_hieu = gon(lines[0]);
            let vv = lines.iter().skip(1).copied().filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
            if !vv.is_empty() {
                o.trich_yeu = gon(&vv);
            }
        } else if lines[0].starts_with("Nơi nhận") {
            o.noi_nhan = lines.iter().skip(1).map(|l| l.trim().to_string()).collect();
        } else if ky_re.is_match(lines[0]) {
            o.ky = lines.iter().map(|s| s.to_string()).collect();
        } else if lines[0].starts_with("Kính gửi") {
            o.kinh_gui = lines
                .iter()
                .filter(|x| x.trim() != "Kính gửi:")
                .map(|x| kinh_gui_re.replace(x, "").trim_matches(|c| "- ;.".contains(c)).to_string())
                .collect();
        }
    }
    let body: Vec<String> = d.doan_than.iter().map(|p| p.chu.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if body.first().is_some_and(|s| s.to_uppercase().starts_with("KẾT LUẬN GIÁM ĐỊNH")) {
        o.loai = "ket_luan_giam_dinh".into();
        let mut tieu = Vec::new();
        for x in body.iter().skip(1).take(3) {
            if x != &x.to_uppercase() {
                break;
            }
            tieu.push(x.clone());
        }
        o.trich_yeu = tieu.join(" ");
        o.noi_dung = body.into_iter().skip(1 + tieu.len()).collect();
        o.so_tu = o.noi_dung.iter().map(|x| x.split_whitespace().count()).sum();
        return Ok(o);
    }
    if let Some(dau) = body.first() {
        if let Some(loai) = ten_loai(&dau.to_uppercase()) {
            o.loai = loai.into();
            let mut ty = Vec::new();
            for x in body.iter().skip(1).take(3) {
                if x.starts_with("Kính gửi") || x.starts_with("Căn cứ") || x == &x.to_uppercase() {
                    break;
                }
                ty.push(x.clone());
            }
            o.trich_yeu = ty.join(" ");
        }
    }
    for x in &body {
        if x.starts_with("Kính gửi") && o.kinh_gui.is_empty() {
            o.kinh_gui = vec![kinh_gui_re.replace(x, "").trim().to_string()];
            continue;
        }
        if ten_loai(&x.to_uppercase()).is_some() || x.starts_with("Kính gửi") {
            continue;
        }
        o.noi_dung.push(x.clone());
    }
    o.so_tu = o.noi_dung.iter().map(|x| x.split_whitespace().count()).sum();
    Ok(o)
}

fn liet_ke(thu_muc: &Path, duoi: &str) -> Vec<PathBuf> {
    let mut ds = Vec::new();
    if let Ok(rd) = std::fs::read_dir(thu_muc) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case(duoi)) {
                ds.push(p);
            }
        }
    }
    ds.sort();
    ds
}

/// Lập chỉ mục mọi .docx/.doc trong thư mục mẫu.
pub fn hoc(dd: &DuongDan, mau_dir: Option<&Path>) -> Result<Vec<MauVanBan>, LoiAi> {
    std::fs::create_dir_all(&dd.kho)?;
    let dirs: Vec<PathBuf> = match mau_dir {
        Some(p) => vec![p.to_path_buf()],
        None => vec![dd.mau.clone(), dd.mau_giam_dinh.clone()],
    };
    for d in &dirs {
        for f in liet_ke(d, "doc") {
            if let Err(e) = sang_docx(&f) {
                eprintln!("  bỏ qua {}: {e}", f.display());
            }
        }
    }
    let mut out = Vec::new();
    for d in &dirs {
        for f in liet_ke(d, "docx") {
            if f.file_name().and_then(|s| s.to_str()).is_some_and(|s| s.starts_with("~$")) {
                continue;
            }
            match tach(&f) {
                Ok(o) => {
                    println!("  ✓ {}: {}, {} từ — {}", o.file, o.loai, o.so_tu, o.trich_yeu.chars().take(70).collect::<String>());
                    out.push(o);
                }
                Err(e) => eprintln!("  ✗ {}: {e}", f.file_name().unwrap_or_default().to_string_lossy()),
            }
        }
    }
    std::fs::write(&dd.chi_muc, serde_json::to_string_pretty(&out)?)?;
    Ok(out)
}

/// Chọn văn bản mẫu gần nhất: cùng loại trước, rồi trùng từ khóa.
pub fn chon_vi_du(dd: &DuongDan, loai: &str, yeu_cau: &str, so: usize) -> Result<Vec<MauVanBan>, LoiAi> {
    if !dd.chi_muc.exists() {
        let _ = hoc(dd, None);
    }
    let ds: Vec<MauVanBan> = if dd.chi_muc.exists() { serde_json::from_str(&std::fs::read_to_string(&dd.chi_muc)?)? } else { Vec::new() };
    let tu: std::collections::HashSet<String> =
        Regex::new(r"\w{3,}").unwrap().find_iter(&yeu_cau.to_lowercase()).map(|m| m.as_str().to_string()).collect();
    let mut ds = ds;
    ds.sort_by_key(|o| {
        let noi = format!("{} {}", o.trich_yeu, o.noi_dung.join(" ")).to_lowercase();
        let trung = Regex::new(r"\w{3,}").unwrap().find_iter(&noi).filter(|m| tu.contains(m.as_str())).count();
        std::cmp::Reverse((if o.loai == loai { 100 } else { 0 }) + trung)
    });
    ds.truncate(so);
    Ok(ds)
}
