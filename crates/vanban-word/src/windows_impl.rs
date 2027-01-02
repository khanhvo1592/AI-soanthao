//! Triển khai Windows: COM Word, Windows.Data.Pdf, hộp thoại thư mục.

use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, PoisonError};
use std::thread::JoinHandle;

use windows::core::{BSTR, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, VARIANT_FALSE, VARIANT_TRUE};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, CLSCTX_LOCAL_SERVER, CLSIDFromProgID, COINIT_APARTMENTTHREADED,
    DISPATCH_FLAGS, DISPATCH_METHOD, DISPATCH_PROPERTYGET, DISPATCH_PROPERTYPUT, DISPPARAMS,
};
use windows::Win32::System::Ole::DISPID_PROPERTYPUT;
use windows::Win32::System::Variant::{VariantClear, VARIANT, VT_BOOL, VT_BSTR, VT_DISPATCH, VT_I4};
use windows::Win32::UI::Shell::{SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW};
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
use windows::Storage::StorageFile;

use crate::LoiWord;

fn loi(e: impl std::fmt::Display) -> LoiWord {
    LoiWord::ThongBao(e.to_string())
}

struct ComGuard;

impl ComGuard {
    fn moi() -> Result<Self, LoiWord> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().map_err(loi)?;
        }
        Ok(Self)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn variant_i4(n: i32) -> VARIANT {
    let mut v = VARIANT::default();
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        inner.vt = VT_I4;
        inner.Anonymous.lVal = n;
    }
    v
}

fn variant_bool(b: bool) -> VARIANT {
    let mut v = VARIANT::default();
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        inner.vt = VT_BOOL;
        inner.Anonymous.boolVal = if b { VARIANT_TRUE } else { VARIANT_FALSE };
    }
    v
}

fn variant_bstr(s: &str) -> VARIANT {
    let mut v = VARIANT::default();
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        inner.vt = VT_BSTR;
        inner.Anonymous.bstrVal = ManuallyDrop::new(BSTR::from(s));
    }
    v
}

fn dispatch_tu_variant(v: &VARIANT) -> Result<IDispatch, LoiWord> {
    unsafe {
        let inner = &*v.Anonymous.Anonymous;
        if inner.vt != VT_DISPATCH {
            return Err(LoiWord::ThongBao("Word không trả về đối tượng COM".into()));
        }
        (*inner.Anonymous.pdispVal).clone().ok_or_else(|| LoiWord::ThongBao("Word trả về đối tượng rỗng".into()))
    }
}

fn dispatch_word() -> Result<IDispatch, LoiWord> {
    unsafe {
        let clsid = CLSIDFromProgID(windows::core::w!("Word.Application")).map_err(|_| {
            LoiWord::ThongBao("Không tìm thấy Microsoft Word. Cần cài MS Word để xem trước và chuyển .doc.".into())
        })?;
        CoCreateInstance(&clsid, None, CLSCTX_LOCAL_SERVER).map_err(loi)
    }
}

fn dispid(disp: &IDispatch, ten: &str) -> Result<i32, LoiWord> {
    let mut id = 0i32;
    let h = HSTRING::from(ten);
    let names = [PCWSTR(h.as_ptr())];
    unsafe {
        disp.GetIDsOfNames(&GUID::zeroed(), names.as_ptr(), 1, 0, &mut id).map_err(loi)?;
    }
    Ok(id)
}

fn goi(disp: &IDispatch, ten: &str, flags: DISPATCH_FLAGS, args: &mut [VARIANT]) -> Result<VARIANT, LoiWord> {
    let id = dispid(disp, ten)?;
    args.reverse();
    let mut named = DISPID_PROPERTYPUT;
    let put = flags.contains(DISPATCH_PROPERTYPUT);
    let params = DISPPARAMS {
        rgvarg: if args.is_empty() { std::ptr::null_mut() } else { args.as_mut_ptr() },
        rgdispidNamedArgs: if put { &mut named } else { std::ptr::null_mut() },
        cArgs: args.len() as u32,
        cNamedArgs: if put { 1 } else { 0 },
    };
    let mut ket = VARIANT::default();
    unsafe {
        disp.Invoke(id, &GUID::zeroed(), 0, flags, &params, Some(&mut ket), None, None).map_err(loi)?;
    }
    Ok(ket)
}

fn dat(disp: &IDispatch, ten: &str, gt: VARIANT) -> Result<(), LoiWord> {
    let mut args = [gt];
    let mut kq = goi(disp, ten, DISPATCH_PROPERTYPUT, &mut args)?;
    unsafe {
        let _ = VariantClear(&mut kq);
    }
    Ok(())
}

fn lay(disp: &IDispatch, ten: &str) -> Result<IDispatch, LoiWord> {
    let mut kq = goi(disp, ten, DISPATCH_PROPERTYGET, &mut [])?;
    let d = dispatch_tu_variant(&kq)?;
    unsafe {
        let _ = VariantClear(&mut kq);
    }
    Ok(d)
}

fn goi_ham(disp: &IDispatch, ten: &str, args: &mut [VARIANT]) -> Result<VARIANT, LoiWord> {
    goi(disp, ten, DISPATCH_METHOD, args)
}

fn duong_tuyet_doi(p: &Path) -> Result<String, LoiWord> {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().map_err(|e| LoiWord::Io { duong_dan: p.to_path_buf(), nguon: e })?.join(p)
    };
    Ok(abs.to_string_lossy().into_owned())
}

/// Luồng của bản Word gần nhất, có thể còn đang đóng.
static WORD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

pub fn cho_word_dong() {
    if let Some(luong) = WORD.lock().unwrap_or_else(PoisonError::into_inner).take() {
        let _ = luong.join();
    }
}

/// Word đóng mất vài giây, nên chạy ở luồng riêng và báo kết quả ngay khi ghi xong file.
/// Mỗi lúc chỉ một bản Word: lần gọi sau đợi bản trước đóng hẳn.
pub fn xuat_word(nguon: &Path, dich: &Path, dinh_dang: i32) -> Result<(), LoiWord> {
    let mut word = WORD.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(luong) = word.take() {
        let _ = luong.join();
    }
    let (gui, nhan) = channel();
    let (nguon, dich) = (nguon.to_path_buf(), dich.to_path_buf());
    *word = Some(std::thread::spawn(move || {
        if let Err(e) = chay_word(&nguon, &dich, dinh_dang, &gui) {
            let _ = gui.send(Err(e)); // đã báo xong từ trước thì lỗi lúc đóng không còn ai nhận
        }
    }));
    nhan.recv().unwrap_or_else(|_| Err(LoiWord::ThongBao("Word dừng giữa chừng".into())))
}

fn chay_word(nguon: &Path, dich: &Path, dinh_dang: i32, gui: &Sender<Result<(), LoiWord>>) -> Result<(), LoiWord> {
    if let Some(thu_muc) = dich.parent() {
        std::fs::create_dir_all(thu_muc).map_err(|e| LoiWord::Io { duong_dan: thu_muc.to_path_buf(), nguon: e })?;
    }
    let _com = ComGuard::moi()?;
    let word = dispatch_word()?;
    let ket = xuat_bang(&word, nguon, dich, dinh_dang, gui);
    // Luôn thoát, kể cả khi mở hay lưu lỗi: không bỏ lại Word chạy ngầm
    let thoat = goi_ham(&word, "Quit", &mut [variant_bool(false)]);
    ket.and(thoat.map(|mut v| unsafe {
        let _ = VariantClear(&mut v);
    }))
}

fn xuat_bang(word: &IDispatch, nguon: &Path, dich: &Path, dinh_dang: i32, gui: &Sender<Result<(), LoiWord>>) -> Result<(), LoiWord> {
    dat(word, "Visible", variant_bool(false))?;
    dat(word, "DisplayAlerts", variant_i4(0))?;
    let docs = lay(word, "Documents")?;
    let src = duong_tuyet_doi(nguon)?;
    let dst = duong_tuyet_doi(dich)?;
    let mut mo_args = [variant_bstr(&src), variant_bool(false), variant_bool(true), variant_bool(false)];
    let mut doc_var = goi_ham(&docs, "Open", &mut mo_args)?;
    let doc = dispatch_tu_variant(&doc_var)?;
    let ket = (|| {
        let mut luu = [variant_bstr(&dst), variant_i4(dinh_dang)];
        let mut k1 = goi_ham(&doc, "SaveAs2", &mut luu)?;
        unsafe {
            let _ = VariantClear(&mut k1);
        }
        if dinh_dang == 17 {
            let _ = gui.send(Ok(())); // PDF đọc được ngay; .docx thì Word còn khóa tới khi đóng văn bản
        }
        let mut dong = [variant_bool(false)];
        let mut k2 = goi_ham(&doc, "Close", &mut dong)?;
        unsafe {
            let _ = VariantClear(&mut k2);
        }
        let _ = gui.send(Ok(()));
        Ok(())
    })();
    unsafe {
        let _ = VariantClear(&mut doc_var);
    }
    ket
}

pub fn pdf_sang_png(pdf: &Path, thu_muc: &Path, ten: &str, dpi: u32) -> Result<Vec<PathBuf>, LoiWord> {
    let _com = ComGuard::moi()?;
    let path = HSTRING::from(duong_tuyet_doi(pdf)?);
    let file = StorageFile::GetFileFromPathAsync(&path).map_err(loi)?.get().map_err(loi)?;
    let doc = PdfDocument::LoadFromFileAsync(&file).map_err(loi)?.get().map_err(loi)?;
    let so = doc.PageCount().map_err(loi)?;
    let mut ra = Vec::new();
    for i in 0..so {
        let page = doc.GetPage(i).map_err(loi)?;
        let stream = InMemoryRandomAccessStream::new().map_err(loi)?;
        let kich = page.Size().map_err(loi)?;
        let opts = PdfPageRenderOptions::new().map_err(loi)?;
        let rong = ((kich.Width as f64) * (dpi as f64) / 96.0).round() as u32;
        opts.SetDestinationWidth(rong.max(1)).map_err(loi)?;
        page.RenderWithOptionsToStreamAsync(&stream, &opts).map_err(loi)?.get().map_err(loi)?;
        stream.Seek(0).map_err(loi)?;
        let size = stream.Size().map_err(loi)? as u32;
        let input = stream.GetInputStreamAt(0).map_err(loi)?;
        let reader = DataReader::CreateDataReader(&input).map_err(loi)?;
        reader.LoadAsync(size).map_err(loi)?.get().map_err(loi)?;
        let mut buf = vec![0u8; size as usize];
        reader.ReadBytes(&mut buf).map_err(loi)?;
        let png = thu_muc.join(format!("{ten}_trang{}.png", i + 1));
        std::fs::write(&png, buf).map_err(|e| LoiWord::Io { duong_dan: png.clone(), nguon: e })?;
        ra.push(png);
        let _ = page.Close();
    }
    Ok(ra)
}

pub fn mo_bang_he_thong(duong_dan: &Path) -> Result<(), LoiWord> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", &duong_dan.to_string_lossy()])
        .spawn()
        .map_err(|e| LoiWord::Io { duong_dan: duong_dan.to_path_buf(), nguon: e })?;
    Ok(())
}

pub fn chon_thu_muc(tieu_de: &str) -> Result<String, LoiWord> {
    let _com = ComGuard::moi()?;
    let title = HSTRING::from(tieu_de);
    let mut display = [0u16; 260];
    let info = BROWSEINFOW {
        hwndOwner: HWND::default(),
        pidlRoot: std::ptr::null_mut(),
        pszDisplayName: windows::core::PWSTR(display.as_mut_ptr()),
        lpszTitle: PCWSTR(title.as_ptr()),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        lpfn: None,
        lParam: windows::Win32::Foundation::LPARAM(0),
        iImage: 0,
    };
    unsafe {
        let pidl = SHBrowseForFolderW(&info);
        if pidl.is_null() {
            return Ok(String::new());
        }
        let mut path = [0u16; 260];
        if !SHGetPathFromIDListW(pidl, &mut path).as_bool() {
            return Ok(String::new());
        }
        Ok(String::from_utf16_lossy(&path).trim_end_matches('\0').to_string())
    }
}
