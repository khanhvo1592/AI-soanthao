//! Cây XML tối giản để đọc WordprocessingML.

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::loi::LoiKiemTra;

#[derive(Debug, Clone, Default)]
pub struct Nut {
    pub ten: String,
    pub thuoc_tinh: Vec<(String, String)>,
    pub con: Vec<Nut>,
    pub chu: String,
}

impl Nut {
    pub fn thuoc_tinh(&self, ten: &str) -> Option<&str> {
        self.thuoc_tinh.iter().find(|(k, _)| k == ten || k.ends_with(&format!(":{ten}"))).map(|(_, v)| v.as_str())
    }

    pub fn con_dau(&self, ten: &str) -> Option<&Nut> {
        self.con.iter().find(|c| c.ten == ten)
    }

    pub fn cac_con<'a>(&'a self, ten: &'a str) -> impl Iterator<Item = &'a Nut> {
        self.con.iter().filter(move |c| c.ten == ten)
    }

    pub fn tim_sau<'a>(&'a self, ten: &str) -> Option<&'a Nut> {
        if self.ten == ten {
            return Some(self);
        }
        self.con.iter().find_map(|c| c.tim_sau(ten))
    }

    pub fn moi_nut<'a>(&'a self, ten: &'a str, ra: &mut Vec<&'a Nut>) {
        if self.ten == ten {
            ra.push(self);
        }
        for c in &self.con {
            c.moi_nut(ten, ra);
        }
    }
}

fn ten_cuc_bo(ten: &[u8]) -> String {
    let s = String::from_utf8_lossy(ten);
    s.rsplit_once(':').map(|(_, t)| t.to_string()).unwrap_or_else(|| s.into_owned())
}

fn nut_tu_the(e: &quick_xml::events::BytesStart<'_>) -> Result<Nut, LoiKiemTra> {
    let mut thuoc_tinh = Vec::new();
    for a in e.attributes() {
        let a = a.map_err(|e| LoiKiemTra::Xml(e.to_string()))?;
        let k = String::from_utf8_lossy(a.key.as_ref()).into_owned();
        let v = a.unescape_value().map_err(|e| LoiKiemTra::Xml(e.to_string()))?.into_owned();
        thuoc_tinh.push((k, v));
    }
    Ok(Nut { ten: ten_cuc_bo(e.name().as_ref()), thuoc_tinh, con: Vec::new(), chu: String::new() })
}

/// Đọc XML thành cây; bỏ nút gốc giả, trả về phần tử tài liệu.
pub fn doc_cay(xml: &str) -> Result<Nut, LoiKiemTra> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut stack = vec![Nut { ten: "#goc".into(), ..Nut::default() }];
    loop {
        match reader.read_event().map_err(|e| LoiKiemTra::Xml(e.to_string()))? {
            Event::Start(e) => stack.push(nut_tu_the(&e)?),
            Event::Empty(e) => {
                let n = nut_tu_the(&e)?;
                stack.last_mut().expect("stack").con.push(n);
            }
            Event::Text(t) => {
                let s = t.unescape().map_err(|e| LoiKiemTra::Xml(e.to_string()))?;
                stack.last_mut().expect("stack").chu.push_str(&s);
            }
            Event::CData(t) => {
                stack.last_mut().expect("stack").chu.push_str(&String::from_utf8_lossy(t.as_ref()));
            }
            Event::End(_) => {
                let n = stack.pop().ok_or_else(|| LoiKiemTra::Xml("thẻ đóng thừa".into()))?;
                stack.last_mut().ok_or_else(|| LoiKiemTra::Xml("thẻ đóng ngoài gốc".into()))?.con.push(n);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let goc = stack.pop().ok_or_else(|| LoiKiemTra::Xml("XML rỗng".into()))?;
    goc.con.into_iter().next().ok_or_else(|| LoiKiemTra::Xml("không có phần tử gốc".into()))
}

/// Bật/tắt thuộc tính kiểu OOXML (`w:b`, `w:i`): không có thẻ = None; `0`/`false`/`off` = Some(false).
pub fn bat_tat(pr: Option<&Nut>, ten: &str) -> Option<bool> {
    let e = pr?.con_dau(ten)?;
    Some(!matches!(e.thuoc_tinh("val"), Some("0" | "false" | "off")))
}
