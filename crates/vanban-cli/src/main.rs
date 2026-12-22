//! `soanthao` — lệnh dòng lệnh của ứng dụng soạn thảo văn bản.
//!
//! - `tao`: dựng file .docx đúng thể thức từ spec JSON.
//! - `kiem-spec`: đọc spec JSON, ghép với hồ sơ cơ quan và in phần đầu văn bản.
//!
//! Lệnh `kiem-tra`, `xem-truoc` sẽ thêm khi có vanban-kiemtra.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use vanban_core::the_thuc::{phan_loai_dong, Dong};
use vanban_core::{HoSoCoQuan, Khoi, Spec, VanBanDay};

#[derive(Parser)]
#[command(name = "soanthao", version, about = "Soạn thảo văn bản hành chính đúng thể thức NĐ 30/2020/NĐ-CP")]
struct Cli {
    #[command(subcommand)]
    lenh: Lenh,
}

#[derive(Subcommand)]
enum Lenh {
    /// Dựng file Word (.docx) đúng thể thức từ một spec JSON.
    Tao {
        /// File spec JSON.
        spec: PathBuf,
        /// File .docx đầu ra; bỏ trống thì cùng tên với spec.
        ra: Option<PathBuf>,
        /// Hồ sơ cơ quan (cau-hinh.json); bỏ trống thì dùng hồ sơ mẫu.
        #[arg(long)]
        ho_so: Option<PathBuf>,
    },
    /// Kiểm tra một spec JSON và in tóm tắt phần đầu văn bản.
    KiemSpec {
        /// File spec JSON.
        spec: PathBuf,
        /// Hồ sơ cơ quan (cau-hinh.json); bỏ trống thì dùng hồ sơ mẫu.
        #[arg(long)]
        ho_so: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    match chay(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Lỗi: {e}");
            ExitCode::FAILURE
        }
    }
}

fn doc_ho_so(ho_so: Option<PathBuf>) -> Result<HoSoCoQuan, vanban_core::Loi> {
    match ho_so {
        Some(p) => HoSoCoQuan::doc_file(&p),
        None => Ok(HoSoCoQuan::mau()),
    }
}

fn chay(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.lenh {
        Lenh::Tao { spec, ra, ho_so } => {
            let hs = doc_ho_so(ho_so)?;
            let vb = VanBanDay::tu_spec(Spec::doc_file(&spec)?, &hs)?;
            let ra = ra.unwrap_or_else(|| spec.with_extension("docx"));
            vanban_docx::ghi_file(&vb, &ra)?;
            println!("Đã tạo: {}", ra.display());
            Ok(())
        }
        Lenh::KiemSpec { spec, ho_so } => {
            let hs = doc_ho_so(ho_so)?;
            let vb = VanBanDay::tu_spec(Spec::doc_file(&spec)?, &hs)?;
            println!("Loại:        {:?}", vb.loai);
            println!("Cơ quan:     {} / {}", vb.co_quan_chu_quan, vb.co_quan.join(" "));
            if !vb.loai.la_giam_dinh() {
                println!("Số ký hiệu:  {}", vb.so_ky_hieu);
            }
            println!("Ngày tháng:  {}", vb.dia_danh_ngay_thang);
            if let Some((ten, _)) = &vb.ten_loai {
                println!("Tên loại:    {ten}");
            }
            println!("Trích yếu:   {}", vb.trich_yeu.replace('\n', " "));
            let (mut dong, mut bang, mut tieu_de) = (0, 0, 0);
            for k in &vb.noi_dung {
                match k {
                    Khoi::Dong(s) => match phan_loai_dong(s, vb.loai) {
                        Some(Dong::TieuDe1 { .. } | Dong::TieuDe2(_) | Dong::TieuDe3(_)) => tieu_de += 1,
                        Some(_) => dong += 1,
                        None => {}
                    },
                    Khoi::Bang(_) => bang += 1,
                    Khoi::CanCu { can_cu } => dong += can_cu.len(),
                }
            }
            println!("Nội dung:    {dong} đoạn, {tieu_de} tiêu đề, {bang} bảng");
            if !vb.loai.la_giam_dinh() {
                println!("Nơi nhận:    {}", vb.noi_nhan.join(" | "));
            }
            let ky = &vb.ky;
            let ky_dong: Vec<&str> =
                [&ky.quyen_han, &ky.chuc_vu, &ky.ho_ten].into_iter().map(String::as_str).filter(|x| !x.is_empty()).collect();
            println!("Người ký:    {}", ky_dong.join(" - "));
            Ok(())
        }
    }
}
