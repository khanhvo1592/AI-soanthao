//! Đặc tả văn bản (spec JSON). Giữ đúng định dạng của bản Python để dùng lại các file cũ.

use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::{Loi, NguoiKy};

/// Loại văn bản; tên JSON trùng với khóa `loai` của bản Python.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaiVanBan {
    #[default]
    CongVan,
    QuyetDinh,
    ToTrinh,
    KeHoach,
    BaoCao,
    ThongBao,
    GiayMoi,
    HuongDan,
    BienBan,
    ChuongTrinh,
    PhuongAn,
    DeAn,
    QuyChe,
    KetLuanGiamDinh,
    GhiNhanGiamDinh,
}

impl LoaiVanBan {
    pub const TAT_CA: [LoaiVanBan; 15] = [
        Self::CongVan, Self::QuyetDinh, Self::ToTrinh, Self::KeHoach, Self::BaoCao,
        Self::ThongBao, Self::GiayMoi, Self::HuongDan, Self::BienBan, Self::ChuongTrinh,
        Self::PhuongAn, Self::DeAn, Self::QuyChe, Self::KetLuanGiamDinh, Self::GhiNhanGiamDinh,
    ];

    /// (Tên loại in hoa, ký hiệu loại) theo Phụ lục III NĐ 30; công văn không có tên loại.
    pub fn ten_va_ky_hieu(self) -> Option<(&'static str, &'static str)> {
        use LoaiVanBan::*;
        Some(match self {
            CongVan => return None,
            QuyetDinh => ("QUYẾT ĐỊNH", "QĐ"),
            ToTrinh => ("TỜ TRÌNH", "TTr"),
            KeHoach => ("KẾ HOẠCH", "KH"),
            BaoCao => ("BÁO CÁO", "BC"),
            ThongBao => ("THÔNG BÁO", "TB"),
            GiayMoi => ("GIẤY MỜI", "GM"),
            HuongDan => ("HƯỚNG DẪN", "HD"),
            BienBan => ("BIÊN BẢN", "BB"),
            ChuongTrinh => ("CHƯƠNG TRÌNH", "CTr"),
            PhuongAn => ("PHƯƠNG ÁN", "PA"),
            DeAn => ("ĐỀ ÁN", "ĐA"),
            QuyChe => ("QUY CHẾ", "QC"),
            KetLuanGiamDinh => ("KẾT LUẬN GIÁM ĐỊNH", ""),
            GhiNhanGiamDinh => ("VĂN BẢN GHI NHẬN", ""),
        })
    }

    /// Kết luận / ghi nhận giám định dùng bố cục riêng (không số ký hiệu, không nơi nhận).
    pub fn la_giam_dinh(self) -> bool {
        matches!(self, Self::KetLuanGiamDinh | Self::GhiNhanGiamDinh)
    }
}

/// Một chuỗi hoặc danh sách chuỗi (dùng cho "Kính gửi", tiêu đề phụ…).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MotHoacNhieu {
    MotNoi(String),
    NhieuNoi(Vec<String>),
}

impl MotHoacNhieu {
    pub fn danh_sach(&self) -> Vec<String> {
        match self {
            Self::MotNoi(x) => vec![x.clone()],
            Self::NhieuNoi(v) => v.clone(),
        }
    }
}

/// Bảng kẻ ô trong nội dung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bang {
    pub bang: Vec<Vec<O>>,
    /// Độ rộng từng cột (cm); thiếu thì chia đều.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub do_rong: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tieu_de: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub co_chu: Option<f64>,
    /// Hàng đầu là hàng tiêu đề (đậm, căn giữa); mặc định có.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dong_tieu_de: Option<bool>,
    /// Bảng rộng: đặt trên trang giấy nằm ngang riêng (NĐ 30, Phụ lục I, Phần I, Mục I.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ngang: Option<bool>,
}

/// Một phụ lục kèm theo văn bản (NĐ 30, Phụ lục I, Phần I, Mục III.1). Số thứ tự tự đánh.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PhuLuc {
    /// Tên phụ lục; xuống dòng bằng "\n".
    pub ten: String,
    pub noi_dung: Vec<Khoi>,
    /// Cả phụ lục trình bày theo chiều ngang khổ giấy.
    pub ngang: bool,
    /// Ghi đè dòng "(Kèm theo …)"; bỏ trống thì tự ghép từ số, ngày và tên cơ quan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kem_theo: Option<String>,
}

/// Nội dung một ô bảng: nhận chuỗi, số hoặc giá trị đúng/sai (in như `str()` của Python).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct O(pub String);

impl<'de> Deserialize<'de> for O {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(O(match Value::deserialize(d)? {
            Value::String(x) => x,
            Value::Null => "None".into(),
            Value::Bool(b) => if b { "True" } else { "False" }.into(),
            Value::Number(n) => n.to_string(),
            khac => khac.to_string(),
        }))
    }
}

/// Một khối trong `noi_dung`: một dòng văn bản, một bảng, hoặc nhóm căn cứ (trong QĐ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Khoi {
    Dong(String),
    Bang(Bang),
    CanCu { can_cu: Vec<String> },
}

/// Thông số trình bày (khóa `cau_hinh` trong spec); thiếu thì theo NĐ 30 / mẫu của Sở.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrinhBay {
    pub le: Le,
    pub co_chu: f64,
    pub thut_dau_dong: f64,
    pub cach_doan_truoc: f64,
    pub cach_doan_sau: f64,
    pub gian_dong: f64,
    /// Giãn dòng nội dung kết luận giám định.
    pub gian_dong_kl: f64,
    /// Cách đánh số trang.
    pub so_trang: SoTrang,
}

/// Cách đánh số trang; mặc định theo NĐ 30, Phụ lục I, Phần I, Mục I.7: từ số 1, canh giữa
/// trong phần lề trên, cỡ 13-14, không hiện ở trang thứ nhất, phụ lục đánh số riêng.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoTrang {
    /// Có in số trang hay không.
    pub hien: bool,
    pub vi_tri: ViTriSoTrang,
    pub can_le: CanSoTrang,
    pub co_chu: f64,
    /// Số của trang đầu tiên.
    pub bat_dau: u32,
    /// Hiện số cả ở trang đầu văn bản và trang đầu phụ lục.
    pub trang_dau: bool,
    /// Mỗi phụ lục đánh số lại từ 1; tắt thì số chạy tiếp từ văn bản sang phụ lục.
    pub phu_luc_rieng: bool,
}

impl Default for SoTrang {
    fn default() -> Self {
        Self {
            hien: true,
            vi_tri: ViTriSoTrang::Tren,
            can_le: CanSoTrang::Giua,
            co_chu: 13.0,
            bat_dau: 1,
            trang_dau: false,
            phu_luc_rieng: true,
        }
    }
}

/// Số trang nằm trong lề trên (đầu trang) hay lề dưới (chân trang).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViTriSoTrang {
    Tren,
    Duoi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanSoTrang {
    Trai,
    Giua,
    Phai,
}

/// Lề trang (cm).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Le {
    pub tren: f64,
    pub duoi: f64,
    pub trai: f64,
    pub phai: f64,
}

impl Default for TrinhBay {
    fn default() -> Self {
        Self {
            le: Le { tren: 2.0, duoi: 2.0, trai: 3.0, phai: 2.0 },
            co_chu: 14.0,
            thut_dau_dong: 1.27,
            cach_doan_truoc: 6.0,
            cach_doan_sau: 0.0,
            gian_dong: 1.0,
            gian_dong_kl: 1.25,
            so_trang: SoTrang::default(),
        }
    }
}

impl TrinhBay {
    /// Mặc định rồi ghi đè từng khóa có trong `ghi_de` (giống `{**DEFAULT, **cau_hinh}`).
    pub fn tu_ghi_de(ghi_de: &Map<String, Value>) -> Result<Self, Loi> {
        let mut goc = serde_json::to_value(Self::default()).expect("TrinhBay tuần tự hóa được");
        let obj = goc.as_object_mut().expect("đối tượng");
        for (k, v) in ghi_de {
            if obj.contains_key(k) {
                obj.insert(k.clone(), v.clone());
            }
        }
        serde_json::from_value(goc).map_err(|e| Loi::Json { vi_tri: "cau_hinh".into(), nguon: e })
    }
}

/// Đặc tả một văn bản. Trường nào để trống thì lấy theo hồ sơ cơ quan khi hoàn thiện.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spec {
    pub loai: LoaiVanBan,
    /// Loại văn bản tự nêu (khác danh sách có sẵn), kèm `ky_hieu_loai`.
    pub ten_loai: Option<String>,
    pub ky_hieu_loai: Option<String>,

    // --- phần đầu ---
    pub co_quan_chu_quan: Option<String>,
    pub co_quan: Option<Vec<String>>,
    pub viet_tat_co_quan: Option<String>,
    pub dia_danh: Option<String>,
    pub don_vi_soan: Option<String>,
    pub ky_hieu_kem_don_vi: Option<bool>,
    pub so: Option<String>,
    pub so_ky_hieu: Option<String>,
    /// "dd/mm/yyyy"; bỏ trống thì để trống ngày, tháng cho văn thư.
    pub ngay: Option<Value>,
    #[serde(deserialize_with = "so_nguyen_long_leo")]
    pub nam: Option<u32>,
    #[serde(deserialize_with = "so_nguyen_long_leo")]
    pub thang: Option<u32>,
    pub trich_yeu: Option<String>,

    // --- nội dung ---
    pub kinh_gui: Option<MotHoacNhieu>,
    pub cach_kinh_gui: Option<[f64; 2]>,
    pub can_cu: Option<Vec<String>>,
    pub tham_quyen: Option<Vec<String>>,
    pub noi_dung: Vec<Khoi>,
    pub ket: Option<String>,

    // --- phần cuối ---
    pub noi_nhan: Option<Vec<String>>,
    pub ky: Option<NguoiKy>,
    /// Các phụ lục đặt sau phần chữ ký.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phu_luc: Option<Vec<PhuLuc>>,

    // --- giám định tư pháp ---
    pub co_quan_kl: Option<Vec<String>>,
    pub so_qd_trung_cau: Option<String>,
    pub thanh_vien: Option<Vec<String>>,
    pub xac_nhan: Option<String>,
    pub xac_nhan_so: Option<bool>,
    pub tieu_de_xac_nhan: Option<Vec<String>>,
    pub nguoi_giup_viec: Option<Value>,
    pub ten_van_ban: Option<String>,
    pub tieu_de_phu: Option<MotHoacNhieu>,
    pub tieu_de_ky: Option<String>,
    pub hinh_thuc_giam_dinh: Option<String>,

    /// Ghi đè thông số trình bày.
    pub cau_hinh: Map<String, Value>,

    /// Các khóa khác (khóa nội bộ `_lw`, khóa mới…) được giữ nguyên để không mất dữ liệu.
    #[serde(flatten)]
    pub khac: Map<String, Value>,
}

impl Spec {
    pub fn tu_json(json: &str) -> Result<Self, Loi> {
        serde_json::from_str(json).map_err(|e| Loi::Json { vi_tri: "spec".into(), nguon: e })
    }

    pub fn doc_file(duong_dan: &Path) -> Result<Self, Loi> {
        let noi_dung = std::fs::read_to_string(duong_dan)
            .map_err(|e| Loi::DocFile { duong_dan: duong_dan.to_path_buf(), nguon: e })?;
        serde_json::from_str(&noi_dung)
            .map_err(|e| Loi::Json { vi_tri: duong_dan.display().to_string(), nguon: e })
    }

    pub fn trinh_bay(&self) -> Result<TrinhBay, Loi> {
        TrinhBay::tu_ghi_de(&self.cau_hinh)
    }
}

/// Nhận số dạng 12 hoặc "12" (bản Python dùng `int(...)`); rỗng/null là không có.
fn so_nguyen_long_leo<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    use serde::de::Error;
    match Option::<Value>::deserialize(d)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => n
            .as_u64()
            .and_then(|x| u32::try_from(x).ok())
            .map(Some)
            .ok_or_else(|| D::Error::custom(format!("số không hợp lệ: {n}"))),
        Some(Value::String(x)) if x.trim().is_empty() => Ok(None),
        Some(Value::String(x)) => x.trim().parse().map(Some).map_err(|_| D::Error::custom(format!("số không hợp lệ: {x:?}"))),
        Some(khac) => Err(D::Error::custom(format!("cần số, nhận {khac}"))),
    }
}
