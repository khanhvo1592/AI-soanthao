//! Bố cục kết luận giám định tư pháp (giám định tập thể) và văn bản ghi nhận quá trình
//! giám định. Tương ứng `build_ket_luan` trong `tao_van_ban.py`.

use vanban_core::{Khoi, LoaiVanBan, MotHoacNhieu, VanBanDay};

use crate::goi::Trang;
use crate::mo_hinh::{Bang, CanLe, Than};
use crate::van_ban::{bang_so_lieu, can_ngang};
use crate::{doan_nhan_manh, doan_rong, duong_ke, para, Kieu};

const C: CanLe = CanLe::Giua;
const J: CanLe = CanLe::DeuHaiBen;

pub(crate) fn dung(vb: &VanBanDay) -> (Than, Trang) {
    let s = &vb.spec;
    let tb = &vb.trinh_bay;
    let cw = 21.0 - tb.le.trai - tb.le.phai;
    let ghi_nhan = vb.loai == LoaiVanBan::GhiNhanGiamDinh;
    let mut than = Than::default();

    // Phần đầu: cơ quan + "GIÁM ĐỊNH TẬP THỂ" | quốc hiệu, tiêu ngữ (không có số, ngày)
    let (lw, rw) = (8.6, 9.9); // bản gốc rộng ~19 cm, tràn ra ngoài lề trái ~1,2 cm
    let mut b = Bang::bo_cuc(vec![lw, rw], -1.2, 1);
    let l0 = &mut b.hang[0].o[0];
    for x in &vb.co_quan_kl {
        l0.push(para(x, 13.0, false, false, Kieu::can(C)));
    }
    let hinh_thuc = s.hinh_thuc_giam_dinh.as_deref().unwrap_or("GIÁM ĐỊNH TẬP THỂ");
    l0.push(para(hinh_thuc, 13.0, true, false, Kieu::can(C)));
    let r0 = &mut b.hang[0].o[1];
    r0.push(para("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM", 13.0, true, false, Kieu::can(C)));
    r0.push(para("Độc lập - Tự do - Hạnh phúc", 13.0, true, false, Kieu::can(C)));
    r0.push(duong_ke(5.6, rw, 1.0));
    than.them_bang(b);

    // Tên văn bản và tiêu đề phụ
    let ten_mac_dinh = if ghi_nhan { "VĂN BẢN GHI NHẬN" } else { "KẾT LUẬN GIÁM ĐỊNH" };
    let ten = s.ten_van_ban.as_deref().unwrap_or(ten_mac_dinh);
    than.them(para(ten, 14.0, true, false, Kieu::can(C).truoc(24.0).giu()));
    let so_qd = s.so_qd_trung_cau.as_deref().unwrap_or("…");
    let tieu: Vec<String> = match &s.tieu_de_phu {
        Some(MotHoacNhieu::MotNoi(x)) if !x.is_empty() => x.split('\n').map(str::to_string).collect(),
        Some(MotHoacNhieu::NhieuNoi(v)) if !v.is_empty() => v.clone(),
        _ if ghi_nhan => vec!["QUÁ TRÌNH THỰC HIỆN GIÁM ĐỊNH TƯ PHÁP".into()],
        _ => vec!["CÁC NỘI DUNG THEO QUYẾT ĐỊNH TRƯNG CẦU GIÁM ĐỊNH".into(), format!("SỐ {}", so_qd.to_uppercase())],
    };
    let n = tieu.len();
    for (i, x) in tieu.iter().enumerate() {
        let k = Kieu::can(C).sau(if i + 1 == n { 10.0 } else { 0.0 }).giu();
        than.them(para(&x.to_uppercase(), 14.0, true, false, k));
    }

    // Nội dung: "## "/"# " = mục đậm, "### " = đậm nghiêng, "!! " = kết luận đậm gạch chân
    let base = Kieu::can(J).truoc(3.0).sau(3.0).thut(1.0).gian(tb.gian_dong_kl);
    for (i, k) in vb.noi_dung.iter().enumerate() {
        than.xoay(can_ngang(&vb.noi_dung[i..]));
        let x = match k {
            Khoi::Bang(b) => {
                bang_so_lieu(&mut than, b, tb);
                continue;
            }
            Khoi::CanCu { can_cu } => {
                for x in can_cu {
                    than.them(para(x, 14.0, false, false, base));
                }
                continue;
            }
            Khoi::Dong(x) => x.trim_end(),
        };
        if x.is_empty() {
            continue;
        }
        if x.starts_with("## ") || x.starts_with("# ") {
            let sau = x.split_once(' ').map(|(_, b)| b).unwrap_or("");
            than.them(para(sau, 14.0, true, false, base.giu()));
        } else if let Some(r) = x.strip_prefix("### ") {
            than.them(para(r, 14.0, true, true, base.giu()));
        } else if let Some(r) = x.strip_prefix("!! ") {
            than.them(doan_nhan_manh(r, 14.0, base));
        } else if let Some(r) = x.strip_prefix("> ") {
            than.them(para(r, 14.0, false, true, base));
        } else if x.starts_with("- ") {
            than.them(para(x, 14.0, false, false, base.truoc(1.5).sau(1.5)));
        } else {
            than.them(para(x, 14.0, false, false, base));
        }
    }
    than.xoay(false);
    // Đoạn chốt cuối đi cùng khối chữ ký
    than.giu_doan_cuoi_voi_sau();

    // Chữ ký các thành viên
    let tieu_ky_md = if ghi_nhan { "CÁC GIÁM ĐỊNH VIÊN" } else { "CHỮ KÝ CÁC THÀNH VIÊN GIÁM ĐỊNH TẬP THỂ" };
    let tieu_ky = s.tieu_de_ky.as_deref().unwrap_or(tieu_ky_md);
    than.them(para(tieu_ky, 14.0, true, false, Kieu::can(C).truoc(10.0).giu()));
    than.them(para("(Ký và ghi rõ họ, tên)", 14.0, false, true, Kieu::can(C).giu()));
    let thanh_vien = s.thanh_vien.clone().unwrap_or_default();
    let mut bang_cuoi = None;
    for (k, hang) in thanh_vien.chunks(2).enumerate() {
        let mut tt = Bang::bo_cuc(vec![cw / 2.0, cw / 2.0], 0.0, 1);
        for (j, ten) in hang.iter().enumerate() {
            let truoc = if k == 0 { 70.0 } else { 50.0 };
            tt.hang[0].o[j].push(para(ten, 14.0, true, false, Kieu::can(C).truoc(truoc)));
        }
        if hang.len() == 1 {
            tt.hang[0].o[1].push(doan_rong(Kieu::default()));
        }
        tt.hang[0].khong_tach = true;
        bang_cuoi = Some(than.them_bang(tt));
    }

    // Người giúp việc cho người giám định (nếu có)
    if let Some(gv) = s.nguoi_giup_viec.as_ref().and_then(|v| v.as_object()) {
        if let Some(i) = bang_cuoi {
            than.bang_mut(i).giu_hang_voi_sau(0);
        }
        let lay = |k: &str| gv.get(k).and_then(|v| v.as_str());
        let chuc_danh = lay("chuc_danh").unwrap_or("NGƯỜI GIÚP VIỆC CHO NGƯỜI GIÁM ĐỊNH TƯ PHÁP");
        than.them(para(chuc_danh, 14.0, true, false, Kieu::can(C).truoc(12.0).giu()));
        than.them(para("(Ký và ghi rõ họ, tên)", 14.0, false, true, Kieu::can(C).giu()));
        than.them(para(lay("ho_ten").unwrap_or(""), 14.0, true, false, Kieu::can(C).truoc(70.0)));
    }

    let trang = |tieu_de: String| Trang {
        le_tren: tb.le.tren,
        le_duoi: tb.le.duoi,
        le_trai: tb.le.trai,
        le_phai: tb.le.phai,
        dau_trang: 1.25,
        chan_trang: 1.27,
        co_chu: 14.0,
        so_trang: tb.so_trang,
        tieu_de,
    };
    let co_xac_nhan = s.xac_nhan_so.unwrap_or(!ghi_nhan);
    if !co_xac_nhan {
        return (than, trang(format!("{ten} {}", s.so_qd_trung_cau.as_deref().unwrap_or(""))));
    }

    // Xác nhận của cơ quan
    let n = vb.tieu_de_xac_nhan.len();
    for (i, x) in vb.tieu_de_xac_nhan.iter().enumerate() {
        let k = Kieu::can(C).truoc(if i == 0 { 18.0 } else { 0.0 }).sau(if i + 1 == n { 6.0 } else { 0.0 }).giu();
        than.them(para(x, 14.0, true, false, k));
    }
    if let Some(xn) = s.xac_nhan.as_deref().filter(|x| !x.is_empty()) {
        than.them(para(xn, 14.0, false, false, Kieu::can(J).truoc(3.0).sau(3.0).gian(1.25).giu()));
    }
    let ky = &vb.ky;
    let mut tk = Bang::bo_cuc(vec![cw / 2.0 - 1.0, cw / 2.0 + 1.0], 0.0, 1);
    tk.hang[0].o[0].push(doan_rong(Kieu::default()));
    let o = &mut tk.hang[0].o[1];
    o.push(para(&vb.dia_danh_ngay_thang, 14.0, false, true, Kieu::can(C).truoc(8.0)));
    for dong in [&ky.quyen_han, &ky.chuc_vu] {
        if !dong.is_empty() {
            o.push(para(&dong.to_uppercase(), 14.0, true, false, Kieu::can(C)));
        }
    }
    for _ in 0..ky.dong_trong.unwrap_or(4) {
        o.push(doan_rong(Kieu::can(C)));
    }
    if !ky.ho_ten.is_empty() {
        o.push(para(&ky.ho_ten, 14.0, true, false, Kieu::can(C)));
    }
    tk.hang[0].khong_tach = true;
    than.them_bang(tk);
    let tieu_de = format!("Kết luận giám định {}", s.so_qd_trung_cau.as_deref().unwrap_or(""));
    (than, trang(tieu_de))
}
