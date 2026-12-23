//! Hồ sơ cơ quan: thay cho `MAC_DINH` + `cau-hinh.json` của bản Python.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::Loi;

/// Một người ký: `quyen_han` để trống khi ký thẳng (vd "GIÁM ĐỐC").
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NguoiKy {
    pub quyen_han: String,
    pub chuc_vu: String,
    pub ho_ten: String,
    /// Số dòng trống để ký (mặc định 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dong_trong: Option<u32>,
}

/// Thông tin cơ quan ban hành, đọc từ `cau-hinh.json`.
///
/// Trường thiếu hoặc rỗng trong file lấy theo [`HoSoCoQuan::mau`] (giống `cau_hinh.doc()` cũ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HoSoCoQuan {
    pub co_quan_chu_quan: String,
    /// Tên cơ quan in hoa, mỗi phần tử là một dòng trên văn bản.
    pub co_quan: Vec<String>,
    pub ten_day_du: String,
    pub viet_tat_co_quan: String,
    pub dia_danh: String,
    /// Độ dài gạch dưới tên cơ quan (cm).
    pub do_dai_gach: f64,
    /// Tên cơ quan in hoa đầy đủ (dòng thẩm quyền QĐ, phần xác nhận KLGĐ).
    pub co_quan_kl: Vec<String>,
    pub thu_truong: String,
    pub pho_thu_truong: String,
    pub phong: Vec<String>,
    pub phong_mac_dinh: String,
    pub nguoi_ky: Vec<NguoiKy>,
    pub noi_nhan_mac_dinh: Vec<String>,
    pub thanh_vien_giam_dinh: Vec<String>,
    pub dia_chi: String,
}

impl Default for HoSoCoQuan {
    fn default() -> Self {
        Self::mau()
    }
}

fn s(x: &str) -> String {
    x.to_string()
}

impl HoSoCoQuan {
    /// Hồ sơ mẫu công khai ("Sở Y tỉnh X"), trùng với `cau-hinh.mau.json`.
    pub fn mau() -> Self {
        Self {
            co_quan_chu_quan: s("UBND TỈNH X"),
            co_quan: vec![s("SỞ Y")],
            ten_day_du: s("Sở Y tỉnh X"),
            viet_tat_co_quan: s("SY"),
            dia_danh: s("X"),
            do_dai_gach: 2.3,
            co_quan_kl: vec![s("SỞ Y"), s("TỈNH X")],
            thu_truong: s("GIÁM ĐỐC"),
            pho_thu_truong: s("PHÓ GIÁM ĐỐC"),
            phong: vec![s("VP"), s("P1")],
            phong_mac_dinh: s("VP"),
            nguoi_ky: vec![
                NguoiKy { quyen_han: s("KT. GIÁM ĐỐC"), chuc_vu: s("PHÓ GIÁM ĐỐC"), ho_ten: s("Nguyễn Văn A"), dong_trong: None },
                NguoiKy { quyen_han: s(""), chuc_vu: s("GIÁM ĐỐC"), ho_ten: s("Trần Văn B"), dong_trong: None },
                NguoiKy { quyen_han: s("TL. GIÁM ĐỐC"), chuc_vu: s("CHÁNH VĂN PHÒNG"), ho_ten: s(""), dong_trong: None },
            ],
            noi_nhan_mac_dinh: vec![s("Như trên;"), s("Lưu: VT, VP.")],
            thanh_vien_giam_dinh: vec![s("Lê Thị C"), s("Phạm Thị D")],
            dia_chi: s("số …, đường …, phường …, tỉnh X"),
        }
    }

    /// Đọc hồ sơ từ chuỗi JSON; trường thiếu, `null` hoặc rỗng giữ giá trị mẫu.
    pub fn tu_json(json: &str) -> Result<Self, Loi> {
        let gia_tri: serde_json::Value = serde_json::from_str(json)
            .map_err(|e| Loi::Json { vi_tri: "hồ sơ cơ quan".into(), nguon: e })?;
        let serde_json::Value::Object(doc) = gia_tri else {
            return Err(Loi::Spec("hồ sơ cơ quan phải là một đối tượng JSON".into()));
        };
        let mut goc = serde_json::to_value(Self::mau()).expect("hồ sơ mẫu luôn tuần tự hóa được");
        let obj = goc.as_object_mut().expect("hồ sơ là đối tượng");
        for (k, v) in doc {
            let rong = v.is_null() || v.as_str().is_some_and(str::is_empty);
            if obj.contains_key(&k) && !rong {
                obj.insert(k, v);
            }
        }
        serde_json::from_value(goc).map_err(|e| Loi::Json { vi_tri: "hồ sơ cơ quan".into(), nguon: e })
    }

    /// Đọc `cau-hinh.json`; file không có thì dùng hồ sơ mẫu.
    pub fn doc_file(duong_dan: &Path) -> Result<Self, Loi> {
        match std::fs::read_to_string(duong_dan) {
            Ok(noi_dung) => Self::tu_json(&noi_dung),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::mau()),
            Err(e) => Err(Loi::DocFile { duong_dan: duong_dan.to_path_buf(), nguon: e }),
        }
    }

    /// Ghi hồ sơ ra `cau-hinh.json` (UTF-8, thụt 2 khoảng).
    pub fn ghi_file(&self, duong_dan: &Path) -> Result<(), Loi> {
        if let Some(thu_muc) = duong_dan.parent() {
            std::fs::create_dir_all(thu_muc).map_err(|e| Loi::DocFile { duong_dan: thu_muc.to_path_buf(), nguon: e })?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| Loi::Json { vi_tri: "hồ sơ cơ quan".into(), nguon: e })?;
        std::fs::write(duong_dan, json + "\n").map_err(|e| Loi::DocFile { duong_dan: duong_dan.to_path_buf(), nguon: e })
    }

    /// Ghép JSON người dùng gửi lên với hồ sơ hiện tại; trường rỗng giữ giá trị cũ.
    pub fn cap_nhat_tu_json(&self, json: &str) -> Result<Self, Loi> {
        let gia_tri: serde_json::Value = serde_json::from_str(json)
            .map_err(|e| Loi::Json { vi_tri: "hồ sơ cơ quan".into(), nguon: e })?;
        let serde_json::Value::Object(doc) = gia_tri else {
            return Err(Loi::Spec("hồ sơ cơ quan phải là một đối tượng JSON".into()));
        };
        let mut goc = serde_json::to_value(self).expect("hồ sơ luôn tuần tự hóa được");
        let obj = goc.as_object_mut().expect("hồ sơ là đối tượng");
        for (k, v) in doc {
            let rong = v.is_null() || v.as_str().is_some_and(str::is_empty);
            if obj.contains_key(&k) && !rong {
                obj.insert(k, v);
            }
        }
        serde_json::from_value(goc).map_err(|e| Loi::Json { vi_tri: "hồ sơ cơ quan".into(), nguon: e })
    }

    /// Dòng thẩm quyền của Quyết định, vd ["GIÁM ĐỐC SỞ Y", "TỈNH X"].
    pub fn tham_quyen(&self) -> Vec<String> {
        self.co_quan_kl_co_tien_to(&self.thu_truong)
    }

    /// Tiêu đề phần xác nhận của kết luận giám định, vd ["XÁC NHẬN CỦA SỞ Y", "TỈNH X"].
    pub fn tieu_de_xac_nhan(&self) -> Vec<String> {
        self.co_quan_kl_co_tien_to("XÁC NHẬN CỦA")
    }

    fn co_quan_kl_co_tien_to(&self, tien_to: &str) -> Vec<String> {
        let mut it = self.co_quan_kl.iter();
        let dau = it.next().map(String::as_str).unwrap_or_default();
        let mut kq = vec![format!("{tien_to} {dau}").trim().to_string()];
        kq.extend(it.cloned());
        kq
    }
}
