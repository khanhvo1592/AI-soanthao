//! Bố cục văn bản hành chính thông thường (công văn, quyết định, tờ trình…).
//! Tương ứng `build`, `header_block`, `ten_loai_block`, `kinh_gui_block`,
//! `body_block`, `table_block`, `sign_block` trong `tao_van_ban.py`.

use std::sync::LazyLock;

use regex::Regex;
use vanban_core::the_thuc::{nhan_phu_luc, phan_loai_dong, Dong};
use vanban_core::{Khoi, LoaiVanBan, TrinhBay, VanBanDay};

use crate::goi::Trang;
use crate::mo_hinh::{Bang, CanLe, Hang, KieuBang, PhanTrang, PhanTu, Than};
use crate::{doan_nhan_manh, doan_rong, duong_ke, para, Kieu};

const C: CanLe = CanLe::Giua;
const J: CanLe = CanLe::DeuHaiBen;
const L: CanLe = CanLe::Trai;
const R: CanLe = CanLe::Phai;

pub(crate) fn dung(vb: &VanBanDay) -> (Than, Trang) {
    let tb = &vb.trinh_bay;
    let cw = 21.0 - tb.le.trai - tb.le.phai;
    let mut than = Than::default();

    phan_dau(&mut than, vb, cw);
    if let Some((ten, _)) = &vb.ten_loai {
        ten_loai(&mut than, vb, ten, cw);
    }
    let base = kieu_noi_dung(tb);
    if vb.loai == LoaiVanBan::QuyetDinh {
        let n = vb.tham_quyen.len();
        for (i, x) in vb.tham_quyen.iter().enumerate() {
            let k = Kieu::can(C).truoc(if i == 0 { 12.0 } else { 0.0 }).sau(if i + 1 == n { 6.0 } else { 0.0 });
            than.them(para(&x.to_uppercase(), 14.0, true, false, k));
        }
        let n = vb.can_cu.len();
        for (i, x) in vb.can_cu.iter().enumerate() {
            let x = x.trim_end_matches([' ', ';', '.']);
            let x = format!("{x}{}", if i + 1 < n { ";" } else { "." });
            than.them(para(&x, tb.co_chu, false, true, base));
        }
        than.them(para("QUYẾT ĐỊNH:", 14.0, true, false, Kieu::can(C).truoc(12.0).sau(6.0)));
    } else {
        let [tren, duoi] = vb.spec.cach_kinh_gui.unwrap_or([18.0, 18.0]);
        kinh_gui(&mut than, &vb.kinh_gui, cw, tren, duoi);
        for x in &vb.can_cu {
            than.them(para(x, tb.co_chu, false, false, base));
        }
    }
    noi_dung(&mut than, &vb.noi_dung, tb, vb.loai, false);
    if let Some(ket) = vb.spec.ket.as_deref().filter(|k| !k.is_empty()) {
        than.xoay(false);
        than.them(para(ket, tb.co_chu, false, false, Kieu::can(J).truoc(tb.cach_doan_truoc).thut(tb.thut_dau_dong)));
    }
    // Kết thúc bằng bảng ngang thì chữ ký nằm luôn trên trang ngang, không đứng lẻ một trang
    let cw = be_rong(tb, than.phan.ngang);
    chu_ky(&mut than, vb, cw);

    let trang = Trang {
        le_tren: tb.le.tren,
        le_duoi: tb.le.duoi,
        le_trai: tb.le.trai,
        le_phai: tb.le.phai,
        dau_trang: 1.0,
        chan_trang: 1.0,
        co_chu: tb.co_chu,
        so_trang: tb.so_trang,
        tieu_de: vb.trich_yeu.chars().take(200).collect(),
    };
    (than, trang)
}

/// Các phụ lục sau phần chữ ký: mỗi phụ lục một phần riêng, đánh số trang lại từ 1.
pub(crate) fn phu_luc(than: &mut Than, vb: &VanBanDay) {
    let tong = vb.phu_luc.len();
    for (i, pl) in vb.phu_luc.iter().enumerate() {
        than.sang_phan(PhanTrang { ngang: pl.ngang, phu_luc: true, trang_dau: true });
        let giua = Kieu::can(C).giu();
        than.them(para(&nhan_phu_luc(i + 1, tong), 14.0, true, false, giua));
        for dong in pl.ten.split('\n').map(str::trim).filter(|d| !d.is_empty()) {
            than.them(para(&dong.to_uppercase(), 14.0, true, false, giua));
        }
        let kem = pl.kem_theo.as_deref().filter(|k| !k.trim().is_empty()).unwrap_or(&vb.kem_theo);
        than.them(para(kem, 14.0, false, true, Kieu::can(C).sau(12.0)));
        noi_dung(than, &pl.noi_dung, &vb.trinh_bay, vb.loai, pl.ngang);
    }
}

/// Bề rộng vùng chữ (cm).
fn be_rong(tb: &TrinhBay, ngang: bool) -> f64 {
    (if ngang { 29.7 } else { 21.0 }) - tb.le.trai - tb.le.phai
}

/// Khối đầu danh sách có phải nằm trên trang ngang: bảng ngang, hoặc đề mục đứng ngay trước nó.
pub(crate) fn can_ngang(khoi: &[Khoi]) -> bool {
    for k in khoi {
        match k {
            Khoi::Bang(b) => return b.ngang == Some(true),
            Khoi::Dong(s) if s.starts_with('#') || s.trim().is_empty() => {}
            _ => return false,
        }
    }
    false
}

pub(crate) fn kieu_noi_dung(tb: &TrinhBay) -> Kieu {
    Kieu::can(J).truoc(tb.cach_doan_truoc).sau(tb.cach_doan_sau).thut(tb.thut_dau_dong).gian(tb.gian_dong)
}

/// Bảng 2 cột x 2 hàng: cơ quan | quốc hiệu; số ký hiệu (+ V/v) | địa danh, ngày tháng.
fn phan_dau(than: &mut Than, vb: &VanBanDay, cw: f64) {
    let lw = vb.spec.khac.get("_lw").and_then(|v| v.as_f64()).unwrap_or(6.5);
    let rw = cw - lw + 0.6; // tràn ra ngoài lề ~0,3 cm mỗi bên như mẫu của Sở
    let mut b = Bang::bo_cuc(vec![lw, rw], -0.3, 2);
    let k13 = Kieu::can(C);

    let l0 = &mut b.hang[0].o[0];
    if !vb.co_quan_chu_quan.is_empty() {
        l0.push(para(&vb.co_quan_chu_quan, 13.0, false, false, k13));
    }
    for x in &vb.co_quan {
        l0.push(para(x, 13.0, true, false, k13));
    }
    l0.push(duong_ke(vb.do_dai_gach_co_quan, lw, 1.0));

    let r0 = &mut b.hang[0].o[1];
    r0.push(para("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM", 13.0, true, false, k13));
    r0.push(para("Độc lập - Tự do - Hạnh phúc", 14.0, true, false, k13));
    r0.push(duong_ke(6.0, rw, 1.0));

    let l1 = &mut b.hang[1].o[0];
    l1.push(para(&vb.so_ky_hieu, 13.0, false, false, k13.truoc(6.0)));
    if vb.ten_loai.is_none() && !vb.trich_yeu.is_empty() {
        let ty = if vb.trich_yeu.to_lowercase().starts_with("v/v") {
            vb.trich_yeu.clone()
        } else {
            format!("V/v {}", vb.trich_yeu)
        };
        l1.push(para(&ty, 13.0, false, false, k13.truoc(3.0)));
    }
    b.hang[1].o[1].push(para(&vb.dia_danh_ngay_thang, 14.0, false, true, k13.truoc(6.0)));
    than.them_bang(b);
}

fn ten_loai(than: &mut Than, vb: &VanBanDay, ten: &str, cw: f64) {
    let cach = vb.spec.khac.get("_cach_ten_loai").and_then(|v| v.as_f64()).unwrap_or(18.0);
    than.them(para(ten, 14.0, true, false, Kieu::can(C).truoc(cach).giu()));
    for dong in vb.trich_yeu.split('\n') {
        let dong = dong.trim();
        if !dong.is_empty() {
            than.them(para(dong, 14.0, true, false, Kieu::can(C).giu()));
        }
    }
    than.them(duong_ke(3.0, cw, 2.0));
}

fn kinh_gui(than: &mut Than, ds: &[String], cw: f64, tren: f64, duoi: f64) {
    match ds {
        [] => {}
        [mot] => than.them(para(&format!("Kính gửi: {mot}"), 14.0, false, false, Kieu::can(C).truoc(tren).sau(duoi))),
        _ => {
            let mut b = Bang::bo_cuc(vec![5.0, cw - 5.0], 0.0, 1);
            b.hang[0].o[0].push(para("Kính gửi:", 14.0, false, false, Kieu::can(R).truoc(tren)));
            let n = ds.len();
            for (i, x) in ds.iter().enumerate() {
                let x = x.trim_end_matches([';', '.']);
                let cuoi = if i + 1 == n { "." } else { ";" };
                let k = Kieu::can(L).truoc(if i == 0 { tren } else { 0.0 }).sau(if i + 1 == n { duoi } else { 0.0 });
                b.hang[0].o[1].push(para(&format!("- {x}{cuoi}"), 14.0, false, false, k));
            }
            than.them_bang(b);
        }
    }
}

/// `nen_ngang`: cả phần đang ở khổ ngang (phụ lục ngang).
fn noi_dung(than: &mut Than, khoi: &[Khoi], tb: &TrinhBay, loai: LoaiVanBan, nen_ngang: bool) {
    let sz = tb.co_chu;
    let base = kieu_noi_dung(tb);
    let giua = Kieu { can_le: Some(C), thut: Some(0.0), ..base };
    for (i, k) in khoi.iter().enumerate() {
        than.xoay(nen_ngang || can_ngang(&khoi[i..]));
        match k {
            Khoi::Bang(b) => bang_so_lieu(than, b, tb),
            Khoi::CanCu { can_cu } => {
                for x in can_cu {
                    than.them(para(x, sz, false, true, base));
                }
            }
            Khoi::Dong(s) => match phan_loai_dong(s, loai) {
                None => {}
                Some(Dong::TieuDe3(x)) => than.them(para(x, sz, true, true, base.giu())),
                Some(Dong::TieuDe2(x)) => than.them(para(x, sz, true, false, base.giu())),
                Some(Dong::TieuDe1 { chu, can_giua }) => {
                    let k = if can_giua { giua } else { base };
                    than.them(para(chu, sz, true, false, k.giu()));
                }
                Some(Dong::GiuaNghieng(x)) => than.them(para(x, sz, false, true, giua)),
                Some(Dong::NhanManh(x)) => than.them(doan_nhan_manh(x, sz, base)),
                Some(Dong::GiuaDam(x)) => than.them(para(x, sz, true, false, giua.giu())),
                Some(Dong::Dieu { so_dieu, phan_sau }) => {
                    let mut d = para(so_dieu, sz, true, false, base);
                    d.chu.extend(para(phan_sau, sz, false, false, base).chu);
                    than.them(d);
                }
                Some(Dong::Thuong(x)) => than.them(para(x, sz, false, false, base)),
            },
        }
    }
}

static SO_TT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.?$").unwrap());

/// Bảng kẻ ô: hàng đầu đậm căn giữa; cột đầu là số thứ tự thì căn giữa.
pub(crate) fn bang_so_lieu(than: &mut Than, b: &vanban_core::Bang, tb: &TrinhBay) {
    let ngang = than.phan.ngang;
    let cw = be_rong(tb, ngang);
    let ncol = b.bang.iter().map(Vec::len).max().unwrap_or(0);
    if ncol == 0 {
        return;
    }
    let mut rong: Vec<f64> = match &b.do_rong {
        Some(r) if !r.is_empty() => (0..ncol).map(|j| r.get(j).copied().unwrap_or(cw / ncol as f64)).collect(),
        _ => vec![cw / ncol as f64; ncol],
    };
    let tong: f64 = rong.iter().sum();
    if ngang && tong > 0.0 {
        // độ rộng cột nhập theo trang dọc: giãn đều cho kín trang ngang
        rong.iter_mut().for_each(|r| *r *= cw / tong);
    }
    // python-docx chia đều chiều rộng vùng chữ cho lưới cột (EMU → twips)
    let kho = if ngang { 29.7f64 } else { 21.0 };
    let vung_emu = (kho * 360_000.0).trunc() - (tb.le.trai * 360_000.0).trunc() - (tb.le.phai * 360_000.0).trunc();
    let cot_emu = (vung_emu / ncol as f64).trunc();
    let cot_luoi = vec![(cot_emu / 635.0).round_ties_even() as i64; ncol];

    match b.tieu_de.as_deref().filter(|t| !t.is_empty()) {
        Some(t) => than.them(para(t, 14.0, true, false, Kieu::can(C).truoc(6.0).sau(6.0))),
        None if matches!(than.phan_tu.last(), Some(PhanTu::HetPhan(_))) => {}
        None => than.them(doan_rong(Kieu::default())),
    }
    let sz = b.co_chu.unwrap_or(13.0);
    let co_tieu_de = b.dong_tieu_de.unwrap_or(true);
    let hang = b
        .bang
        .iter()
        .enumerate()
        .map(|(i, r)| Hang {
            o: (0..ncol)
                .map(|j| {
                    let txt = r.get(j).map(|o| o.0.as_str()).unwrap_or("");
                    let hdr = i == 0 && co_tieu_de;
                    let al = if hdr || (j == 0 && SO_TT.is_match(txt)) { C } else { J };
                    vec![para(txt, sz, hdr, false, Kieu::can(al).truoc(3.0).sau(3.0))]
                })
                .collect(),
            khong_tach: false,
            lap_lai: i == 0 && co_tieu_de && (ngang || than.phan.phu_luc),
        })
        .collect();
    than.them_bang(Bang { kieu: KieuBang::Luoi { cot_luoi }, rong, hang });
    than.them(doan_rong(Kieu::default()));
}

/// Nơi nhận | chữ ký; không để khối chữ ký bị tách trang.
fn chu_ky(than: &mut Than, vb: &VanBanDay, cw: f64) {
    let lw = cw / 2.0 - 0.4;
    let mut b = Bang::bo_cuc(vec![lw, cw - lw], 0.0, 1);
    let a = &mut b.hang[0].o[0];
    a.push(para("Nơi nhận:", 12.0, true, true, Kieu::default().truoc(12.0)));
    for x in &vb.noi_nhan {
        a.push(para(&format!("- {x}"), 11.0, false, false, Kieu::can(L)));
    }
    let ky = &vb.ky;
    let o = &mut b.hang[0].o[1];
    let mut dau = true;
    for dong in [&ky.quyen_han, &ky.chuc_vu] {
        if !dong.is_empty() {
            o.push(para(&dong.to_uppercase(), 14.0, true, false, Kieu::can(C).truoc(if dau { 12.0 } else { 0.0 })));
            dau = false;
        }
    }
    for _ in 0..ky.dong_trong.unwrap_or(4) {
        o.push(doan_rong(Kieu::can(C)));
    }
    if !ky.ho_ten.is_empty() {
        o.push(para(&ky.ho_ten, 14.0, true, false, Kieu::can(C)));
    }
    b.hang[0].khong_tach = true;
    b.giu_hang_voi_sau(0);
    than.giu_doan_cuoi_voi_sau();
    than.them_bang(b);
}
