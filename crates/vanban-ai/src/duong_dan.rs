//! Đường dẫn dữ liệu và tài nguyên của ứng dụng.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::loi::LoiAi;

const TEN_APP: &str = "SoanThaoVanBan";

/// Cây thư mục đang dùng.
#[derive(Debug, Clone)]
pub struct DuongDan {
    /// Thư mục tài nguyên chỉ đọc (vi-du, references, giao diện).
    pub tai_nguyen: PathBuf,
    /// Thư mục dữ liệu người dùng.
    pub du_lieu: PathBuf,
    pub van_ban: PathBuf,
    pub mau: PathBuf,
    pub mau_giam_dinh: PathBuf,
    pub kho: PathBuf,
    pub quy_uoc: PathBuf,
    pub chi_muc: PathBuf,
    pub cau_hinh: PathBuf,
    pub vi_du: PathBuf,
    pub dong_goi: bool,
}

#[derive(Serialize, Deserialize)]
struct ViTri {
    du_lieu: String,
}

fn appdata() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".").join("AppData").join("Roaming")).join(TEN_APP)
}

fn documents() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join("Documents")
}

fn tim_goc_ma(bat_dau: &Path) -> Option<PathBuf> {
    let mut p = bat_dau.to_path_buf();
    for _ in 0..8 {
        if p.join("Cargo.toml").exists() && p.join(".claude").exists() {
            return Some(p);
        }
        if !p.pop() {
            break;
        }
    }
    None
}

fn tai_nguyen_mac_dinh() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let canh = dir.join("tai-nguyen");
            if canh.exists() {
                return canh;
            }
            if let Some(goc) = tim_goc_ma(dir) {
                return goc.join(".claude").join("skills").join("soan-van-ban-so");
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if let Some(goc) = tim_goc_ma(&cwd) {
            return goc.join(".claude").join("skills").join("soan-van-ban-so");
        }
    }
    PathBuf::from(".claude/skills/soan-van-ban-so")
}

fn thu_muc_mac_dinh(dong_goi: bool) -> PathBuf {
    if dong_goi {
        documents().join(TEN_APP)
    } else if let Ok(cwd) = std::env::current_dir() {
        tim_goc_ma(&cwd).unwrap_or(cwd)
    } else {
        PathBuf::from(".")
    }
}

fn thu_muc_du_lieu(dong_goi: bool) -> PathBuf {
    if let Ok(p) = std::env::var("SOAN_THAO_DATA") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let vi_tri = appdata().join("vi-tri.json");
    if let Ok(s) = std::fs::read_to_string(&vi_tri) {
        if let Ok(v) = serde_json::from_str::<ViTri>(&s) {
            if !v.du_lieu.is_empty() {
                return PathBuf::from(v.du_lieu);
            }
        }
    }
    thu_muc_mac_dinh(dong_goi)
}

impl DuongDan {
    /// Xác định đường dẫn; `dong_goi` = đang chạy bản cài.
    pub fn moi(dong_goi: bool) -> Self {
        Self::tu(tai_nguyen_mac_dinh(), thu_muc_du_lieu(dong_goi), dong_goi)
    }

    pub fn tu(tai_nguyen: PathBuf, du_lieu: PathBuf, dong_goi: bool) -> Self {
        let van_ban = du_lieu.join("van-ban");
        let mau = du_lieu.join("mau");
        let mau_giam_dinh = du_lieu.join("mau-giam-dinh");
        let kho = du_lieu.join("kho-van-phong");
        Self {
            vi_du: tai_nguyen.join("vi-du"),
            quy_uoc: kho.join("quy-uoc.md"),
            chi_muc: kho.join("chi-muc.json"),
            cau_hinh: du_lieu.join("cau-hinh.json"),
            tai_nguyen,
            du_lieu,
            van_ban,
            mau,
            mau_giam_dinh,
            kho,
            dong_goi,
        }
    }

    /// Tạo cây thư mục; lần đầu chép quy ước mẫu.
    pub fn khoi_tao(&self) -> Result<(), LoiAi> {
        for d in [&self.van_ban, &self.mau, &self.kho] {
            std::fs::create_dir_all(d)?;
        }
        if !self.quy_uoc.exists() {
            let seed = self.tai_nguyen.join("du-lieu-mau").join("quy-uoc.md");
            if seed.exists() {
                std::fs::copy(&seed, &self.quy_uoc)?;
            }
        }
        Ok(())
    }

    pub fn thu_muc_mac_dinh(&self) -> PathBuf {
        thu_muc_mac_dinh(self.dong_goi)
    }

    /// Ghi vị trí thư mục dữ liệu vào `%APPDATA%\SoanThaoVanBan\vi-tri.json`.
    pub fn dat_thu_muc_du_lieu(p: &Path) -> Result<(), LoiAi> {
        std::fs::create_dir_all(appdata())?;
        let json = serde_json::to_string_pretty(&ViTri { du_lieu: p.to_string_lossy().into_owned() })?;
        std::fs::write(appdata().join("vi-tri.json"), json)?;
        Ok(())
    }

    pub fn doc_tai_nguyen(&self, tuong_doi: &str) -> String {
        std::fs::read_to_string(self.tai_nguyen.join(tuong_doi)).unwrap_or_default()
    }
}
