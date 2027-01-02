//! `soanthao` — lệnh dòng lệnh của ứng dụng soạn thảo văn bản.
//!
//! - `tao`: dựng file .docx đúng thể thức từ spec JSON.
//! - `kiem-spec`: đọc spec JSON, ghép với hồ sơ cơ quan và in phần đầu văn bản.
//! - `kiem-tra`: rà soát thể thức một file .docx.
//! - `xem-truoc`: xuất PDF/PNG bằng MS Word; `--docx` chuyển .doc sang .docx.
//! - `hoc-mau`: lập chỉ mục văn bản mẫu cho AI học văn phong.
//! - `so-sanh`: so sánh nội dung hai file .json hoặc .docx.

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
    /// Rà soát thể thức một file .docx.
    KiemTra {
        /// File .docx cần rà.
        docx: PathBuf,
    },
    /// Xuất PDF + PNG từng trang bằng MS Word; `--docx` chuyển .doc sang .docx.
    XemTruoc {
        /// Chuyển .doc sang .docx thay vì xem trước.
        #[arg(long)]
        docx: bool,
        /// File nguồn (.docx hoặc .doc).
        file: PathBuf,
        /// Thư mục chứa PDF/PNG; bỏ trống thì `_xem_truoc` cạnh file.
        thu_muc: Option<PathBuf>,
        /// Độ phân giải ảnh PNG.
        #[arg(default_value_t = 90)]
        dpi: u32,
    },
    /// Đọc thư mục văn bản mẫu và ghi chỉ mục kho văn phong.
    HocMau {
        thu_muc_mau: Option<PathBuf>,
    },
    /// So sánh nội dung hai văn bản (.json hoặc .docx).
    SoSanh {
        /// File bên trái (bản cũ).
        trai: PathBuf,
        /// File bên phải (bản mới).
        phai: PathBuf,
    },
}

fn main() -> ExitCode {
    let kq = chay(Cli::parse());
    vanban_word::cho_word_dong();
    match kq {
        Ok(ma) => ma,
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

fn chay(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match cli.lenh {
        Lenh::Tao { spec, ra, ho_so } => {
            let hs = doc_ho_so(ho_so)?;
            let vb = VanBanDay::tu_spec(Spec::doc_file(&spec)?, &hs)?;
            let ra = ra.unwrap_or_else(|| spec.with_extension("docx"));
            vanban_docx::ghi_file(&vb, &ra)?;
            println!("Đã tạo: {}", ra.display());
            Ok(ExitCode::SUCCESS)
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
            Ok(ExitCode::SUCCESS)
        }
        Lenh::KiemTra { docx } => {
            let kq = vanban_kiemtra::kiem_tra_file(&docx)?;
            kq.in_ra(&docx);
            Ok(if kq.so_loi() == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE })
        }
        Lenh::XemTruoc { docx, file, thu_muc, dpi } => {
            if docx {
                let ra = vanban_word::sang_docx(&file)?;
                println!("{}", ra.display());
            } else {
                let thu_muc = thu_muc.unwrap_or_else(|| file.parent().unwrap_or(file.as_path()).join("_xem_truoc"));
                let kq = vanban_word::xem_truoc(&file, &thu_muc, dpi)?;
                for p in &kq.trang {
                    println!("{}", p.display());
                }
                println!("PDF: {} | số trang: {}", kq.pdf.display(), kq.trang.len());
            }
            Ok(ExitCode::SUCCESS)
        }
        Lenh::HocMau { thu_muc_mau } => {
            let dd = vanban_ai::DuongDan::moi(false);
            dd.khoi_tao()?;
            let ds = vanban_ai::hoc(&dd, thu_muc_mau.as_deref())?;
            println!("Đã học {} văn bản mẫu.", ds.len());
            Ok(ExitCode::SUCCESS)
        }
        Lenh::SoSanh { trai, phai } => {
            let (dong_trai, dong_phai) = doc_cap_so_sanh(&trai, &phai)?;
            let kq = vanban_kiemtra::so_sanh(&dong_trai, &dong_phai, &trai.display().to_string(), &phai.display().to_string());
            kq.in_ra();
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn duoi_file(duong_dan: &std::path::Path) -> String {
    duong_dan.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase()
}

fn doc_dong_so_sanh(duong_dan: &std::path::Path) -> Result<Vec<vanban_kiemtra::DongVanBan>, Box<dyn std::error::Error>> {
    if duoi_file(duong_dan) == "doc" {
        let docx = vanban_word::sang_docx(duong_dan)?;
        return Ok(vanban_kiemtra::dong_tu_docx(&docx)?);
    }
    Ok(vanban_kiemtra::dong_tu_file(duong_dan)?)
}

fn json_sang_docx_tam(spec: &std::path::Path, ten: &str) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let dd = vanban_ai::DuongDan::moi(false);
    let hs = if dd.cau_hinh.exists() { HoSoCoQuan::doc_file(&dd.cau_hinh)? } else { HoSoCoQuan::mau() };
    let vb = VanBanDay::tu_spec(Spec::doc_file(spec)?, &hs)?;
    let thu_muc = std::env::temp_dir().join("soanthao-so-sanh");
    std::fs::create_dir_all(&thu_muc)?;
    let ra = thu_muc.join(ten);
    vanban_docx::ghi_file(&vb, &ra)?;
    Ok(ra)
}

fn doc_cap_so_sanh(
    trai: &std::path::Path,
    phai: &std::path::Path,
) -> Result<(Vec<vanban_kiemtra::DongVanBan>, Vec<vanban_kiemtra::DongVanBan>), Box<dyn std::error::Error>> {
    let t = duoi_file(trai);
    let p = duoi_file(phai);
    let t_json = t == "json";
    let p_json = p == "json";
    if t_json != p_json {
        let trai_docx = if t_json { json_sang_docx_tam(trai, "trai.docx")? } else { trai.to_path_buf() };
        let phai_docx = if p_json { json_sang_docx_tam(phai, "phai.docx")? } else { phai.to_path_buf() };
        return Ok((doc_dong_so_sanh(&trai_docx)?, doc_dong_so_sanh(&phai_docx)?));
    }
    Ok((doc_dong_so_sanh(trai)?, doc_dong_so_sanh(phai)?))
}
