//! Rà cách viện dẫn văn bản theo NĐ 30/2020/NĐ-CP (Phụ lục I, Phần I, Mục II, khoản 6, điểm b):
//! lần đầu ghi đủ tên loại, số ký hiệu, thời gian ban hành, cơ quan ban hành và trích yếu;
//! các lần sau chỉ ghi tên loại và số, ký hiệu. Luật, pháp lệnh chỉ ghi tên loại và tên.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

static VIEN_DAN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(nghị quyết liên tịch|nghị quyết|nghị định|thông tư liên tịch|thông tư|quyết định|chỉ thị|công văn|công điện|",
        r"kế hoạch|thông báo|tờ trình|báo cáo|hướng dẫn|chương trình|kết luận|quy chế|quy định|đề án|phương án|văn bản)",
        r"\s+(?:số:?\s*)?(\d+[a-zđ]?(?:-\p{L}+)?(?:/\d{4})?/\p{L}[\p{L}\d]*(?:[-.&]\p{L}[\p{L}\d]*)*)"
    ))
    .unwrap()
});
static LUAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(Bộ luật|Luật|Pháp lệnh)\s+([^;:.()\n]{2,120}?)\s+((?:số\s+)?\d+/\d{4}/(?:QH|UBTVQH)\d*|ngày\s+\d{1,2}(?:/\d{1,2}/|\s+tháng\s+\d{1,2}\s+năm\s+)\d{4})").unwrap()
});
static NGAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)ngày\s+(?:\d{1,2}/\d{1,2}/\d{4}|\d{1,2}\s+tháng\s+\d{1,2}\s+năm\s+\d{4})").unwrap()
});
static NGAY_LIEN_SAU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[\s,(]*(?:ban hành\s+|ký\s+)?ngày\s+\d").unwrap());
static CO_QUAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:của|do)\s+\p{L}").unwrap());
/// Chữ mở đầu thường gặp của trích yếu.
static TRICH_YEU: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?i)(?:[“"]|\b(?:về|v/v|quy định|ban hành|sửa đổi|bổ sung|phê duyệt|hướng dẫn|bãi bỏ|thay thế|công bố|triển khai|"#,
        r"thực hiện|giao|thành lập|kiện toàn|tăng cường|đẩy mạnh|chấp thuận|đính chính|tổ chức|phân công|ủy quyền|góp ý|đề nghị)\b)"
    ))
    .unwrap()
});
static HET_CAU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r";|\n|\./\.|\.\s+\p{Lu}|\.$").unwrap());
/// Dấu phẩy rồi chữ hoa thường là sang vế khác ("…, Sở Y đề nghị"), trừ tên cơ quan có dấu phẩy.
static SANG_VE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",\s+\p{Lu}").unwrap());

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct KetQuaVienDan {
    /// Số văn bản khác nhau được viện dẫn (không kể luật, pháp lệnh).
    pub so_van_ban: usize,
    pub canh_bao: Vec<String>,
}

/// Phần chữ thuộc về một viện dẫn: từ sau số ký hiệu tới hết câu hoặc viện dẫn kế tiếp.
fn phan_sau(chu: &str) -> &str {
    let het = HET_CAU.find(chu).map_or(chu.len(), |m| m.start());
    &chu[..het]
}

/// Bỏ vế câu sau tên cơ quan để không nhầm lời văn với trích yếu.
fn cat_sang_ve(chu: &str) -> &str {
    for m in SANG_VE.find_iter(chu) {
        let truoc = chu[..m.start()].to_lowercase();
        if !["văn hóa", "thông tin", "khoa học", "lao động", "nông nghiệp", "gia đình"].iter().any(|t| truoc.ends_with(t)) {
            return &chu[..m.start()];
        }
    }
    chu
}

fn viet_hoa_dau(s: &str) -> String {
    let s = s.to_lowercase();
    let mut c = s.chars();
    c.next().map(|d| d.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Rà các đoạn nội dung theo thứ tự xuất hiện.
pub fn ra_vien_dan<'a>(doan: impl Iterator<Item = &'a str>) -> KetQuaVienDan {
    let mut kq = KetQuaVienDan::default();
    let mut da_gap = HashSet::new();
    let mut da_nhac_lai = HashSet::new();
    let mut luat = HashSet::new();
    for chu in doan {
        let ds: Vec<_> = VIEN_DAN.captures_iter(chu).collect();
        for (i, c) in ds.iter().enumerate() {
            let (ten, so) = (viet_hoa_dau(&c[1]), c[2].to_string());
            let dau = c.get(0).unwrap().end();
            let cuoi = ds.get(i + 1).map_or(chu.len(), |k| k.get(0).unwrap().start());
            let sau = phan_sau(&chu[dau..cuoi]);
            // "Công văn số A … về việc triển khai Nghị định số B": B thuộc trích yếu của A, không phải viện dẫn riêng
            if i > 0 {
                let giua = &chu[ds[i - 1].get(0).unwrap().end()..c.get(0).unwrap().start()];
                if phan_sau(giua) == giua && TRICH_YEU.is_match(cat_sang_ve(giua)) && cat_sang_ve(giua) == giua {
                    continue;
                }
            }
            if da_gap.insert(so.to_uppercase()) {
                let mut thieu = Vec::new();
                if !NGAY.is_match(sau) {
                    thieu.push("ngày ban hành");
                }
                if !CO_QUAN.is_match(sau) {
                    thieu.push("cơ quan ban hành");
                }
                // trích yếu có thể chứa số văn bản khác nên chỉ cần thấy chữ mở đầu
                if !TRICH_YEU.is_match(cat_sang_ve(sau)) {
                    thieu.push("trích yếu");
                }
                if !thieu.is_empty() {
                    kq.canh_bao.push(format!("Viện dẫn lần đầu {ten} số {so} thiếu {}", thieu.join(", ")));
                }
            } else if NGAY_LIEN_SAU.is_match(sau) && da_nhac_lai.insert(so.to_uppercase()) {
                kq.canh_bao.push(format!("{ten} số {so} đã viện dẫn ở trên: các lần sau chỉ ghi tên loại và số, ký hiệu"));
            }
        }
        for c in LUAT.captures_iter(chu) {
            // "Nghị định số … quy định chi tiết Luật A" rồi tới số của văn bản khác thì không tính
            if VIEN_DAN.is_match(&c[0]) || !luat.insert(c[2].to_lowercase()) {
                continue;
            }
            kq.canh_bao.push(format!("Viện dẫn {} {}: NĐ 30 chỉ yêu cầu ghi tên loại và tên, không cần số, ngày", &c[1], &c[2]));
        }
    }
    kq.so_van_ban = da_gap.len();
    kq
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cb(ds: &[&str]) -> Vec<String> {
        ra_vien_dan(ds.iter().copied()).canh_bao
    }

    #[test]
    fn lan_dau_du_lan_sau_gon_thi_dat() {
        let kq = ra_vien_dan(
            [
                "Căn cứ Nghị định số 30/2020/NĐ-CP ngày 05 tháng 3 năm 2020 của Chính phủ về công tác văn thư;",
                "Thực hiện Công văn số 12/SY-VP ngày 05/01/2027 của Sở Y tỉnh X về việc tập huấn kỹ năng số, đơn vị báo cáo.",
                "Các đơn vị thực hiện đúng Nghị định số 30/2020/NĐ-CP và Công văn số 12/SY-VP.",
            ]
            .into_iter(),
        );
        assert_eq!(kq, KetQuaVienDan { so_van_ban: 2, canh_bao: vec![] });
    }

    #[test]
    fn lan_dau_thieu_thanh_phan() {
        assert_eq!(
            cb(&["Thực hiện Quyết định số 15/QĐ-UBND, các đơn vị triển khai."]),
            ["Viện dẫn lần đầu Quyết định số 15/QĐ-UBND thiếu ngày ban hành, cơ quan ban hành"]
        );
        assert_eq!(
            cb(&["Theo Quyết định số 15/QĐ-UBND ngày 05/01/2027 của UBND tỉnh X, Sở Y đề nghị các đơn vị triển khai."]),
            ["Viện dẫn lần đầu Quyết định số 15/QĐ-UBND thiếu trích yếu"]
        );
    }

    #[test]
    fn lan_sau_khong_lap_lai_ngay() {
        let dau = "Thực hiện Kế hoạch số 7/KH-SY ngày 05/01/2027 của Sở Y về tập huấn.";
        let nhac = "Theo Kế hoạch số 7/KH-SY ngày 05/01/2027, lớp học mở 02 ngày.";
        assert_eq!(cb(&[dau, nhac, nhac]), ["Kế hoạch số 7/KH-SY đã viện dẫn ở trên: các lần sau chỉ ghi tên loại và số, ký hiệu"]);
    }

    #[test]
    fn ten_co_quan_co_dau_phay() {
        assert!(cb(&["Căn cứ Thông tư số 1/2027/TT-BVHTTDL ngày 05/01/2027 của Bộ trưởng Bộ Văn hóa, Thể thao và Du lịch quy định về A;"]).is_empty());
    }

    #[test]
    fn van_ban_trong_trich_yeu_khong_tinh() {
        let kq = ra_vien_dan(
            ["Thực hiện Công văn số 12/UBND-VP ngày 09/01/2027 của UBND tỉnh X về việc triển khai Nghị định số 1/2027/NĐ-CP, Sở Y đề nghị:"].into_iter(),
        );
        assert_eq!(kq, KetQuaVienDan { so_van_ban: 1, canh_bao: vec![] });
    }

    #[test]
    fn luat_chi_ghi_ten() {
        assert!(cb(&["Căn cứ Luật Tổ chức chính quyền địa phương;"]).is_empty());
        assert_eq!(cb(&["Căn cứ Luật Giám định tư pháp số 105/2025/QH15;"]).len(), 1);
        assert!(cb(&["Căn cứ Luật Chuyển đổi số ngày 11 tháng 12 năm 2025;"])[0].starts_with("Viện dẫn Luật Chuyển đổi số:"));
        assert!(cb(&["Căn cứ Nghị định số 1/2027/NĐ-CP ngày 05/01/2027 của Chính phủ quy định chi tiết Luật A;"]).is_empty());
    }

    #[test]
    fn khong_nham_ngay_va_phan_so() {
        assert_eq!(ra_vien_dan(["Gửi báo cáo 15/01/2027; đạt 3/4 kế hoạch 12/2027."].into_iter()).so_van_ban, 0);
    }
}
