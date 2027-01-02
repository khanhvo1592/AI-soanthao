//! Rà phụ lục kèm theo văn bản (NĐ 30/2020/NĐ-CP, Phụ lục I, Phần I, Mục III.1).

use std::sync::LazyLock;

use regex::Regex;
use vanban_core::the_thuc::so_la_ma;

use crate::docx::{CanLe, TaiLieu};

static TIEU_DE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*phụ lục(?:\s+(?:số\s+)?([ivxlc]+|\d+))?\s*[.:]?\s*$").unwrap());

/// Trả về (số phụ lục, lỗi, cảnh báo).
pub fn ra_phu_luc(doc: &TaiLieu) -> (usize, Vec<String>, Vec<String>) {
    let (mut loi, mut cb) = (Vec::new(), Vec::new());
    let doan = &doc.doan_than;
    let vi_tri: Vec<usize> =
        (0..doan.len()).filter(|&i| doan[i].can_le == Some(CanLe::Giua) && TIEU_DE.is_match(&doan[i].chu)).collect();
    let n = vi_tri.len();
    if n == 0 {
        return (0, loi, cb);
    }

    if !doan[..vi_tri[0]].iter().any(|d| d.chu.to_lowercase().contains("phụ lục")) {
        cb.push("Nội dung văn bản chưa có chỉ dẫn về Phụ lục (vd \"Phụ lục kèm theo\")".into());
    }
    if n > 1 {
        let so: Vec<String> = vi_tri
            .iter()
            .map(|&i| TIEU_DE.captures(&doan[i].chu).and_then(|c| c.get(1)).map_or("(trống)".into(), |m| m.as_str().to_string()))
            .collect();
        if so.iter().enumerate().any(|(i, s)| *s != so_la_ma(i + 1)) {
            loi.push(format!("Từ hai phụ lục trở lên phải đánh số La Mã liên tiếp I, II…; hiện là {}", so.join(", ")));
        }
    }
    for (k, &i) in vi_tri.iter().enumerate() {
        let ten = doan[i].chu.trim();
        if ten.starts_with("PHỤ LỤC") {
            cb.push(format!("'{ten}': từ 'Phụ lục' viết chữ in thường, đậm, cỡ 14"));
        }
        let het = vi_tri.get(k + 1).copied().unwrap_or(doan.len()).min(i + 7);
        match doan[i + 1..het].iter().find(|d| d.chu.trim().to_lowercase().starts_with("(kèm theo")) {
            None => cb.push(format!("'{ten}' thiếu dòng '(Kèm theo … số … ngày … của …)' dưới tên phụ lục")),
            Some(d) if !d.runs.iter().any(|r| r.nghieng == Some(true)) => cb.push(format!("'{ten}': dòng '(Kèm theo …)' phải in nghiêng")),
            Some(_) => {}
        }
    }
    if doc.cac_phan.iter().filter(|p| p.so_trang_bat_dau == Some(1)).count() < n {
        cb.push("Số trang của phụ lục phải đánh riêng, bắt đầu lại từ 1 ở từng phụ lục".into());
    }
    (n, loi, cb)
}
