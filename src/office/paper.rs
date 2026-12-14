use super::*;
use crate::math::Style;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::time::{SystemTime, UNIX_EPOCH};

const PREFIX: &str = "QFEq_";
thread_local! {static REVIEW:RefCell<Option<(windows::core::IUnknown,i32)>>=const{RefCell::new(None)};}
impl App {
    fn item(&self, i: i32) -> Result<Self> {
        Ok(Self(IDispatch::try_from(&self.invoke(
            "Item",
            DISPATCH_METHOD | DISPATCH_PROPERTYGET,
            vec![i.into()],
        )?)?))
    }
    pub(super) fn put(&self, name: &str, v: V) -> Result<()> {
        self.invoke(name, DISPATCH_PROPERTYPUT, vec![v])?;
        Ok(())
    }
    pub(super) fn float(&self, key: &str) -> Result<f64> {
        Ok(f64::try_from(&self.get(key)?)?)
    }
}
// Preserve the paragraph's own settings. In particular don't force fixed line heights.
#[derive(Default, Debug)]
pub(super) struct Spacing(Vec<(&'static str, f64)>);
impl Spacing {
    pub(super) fn read(range: &App) -> Self {
        let Ok(p) = range.child("ParagraphFormat") else {
            return Self::default();
        };
        let mut values = vec![];
        for name in [
            "SpaceBefore",
            "SpaceAfter",
            "SpaceBeforeAuto",
            "SpaceAfterAuto",
            "LineSpacing",
            "LineSpacingRule",
        ] {
            if let Ok(v) = p.float(name) {
                if v.abs() < 100000. {
                    values.push((name, v));
                }
            }
        }
        Self(values)
    }
    pub(super) fn restore(&self, range: &App) {
        let Ok(p) = range.child("ParagraphFormat") else {
            return;
        };
        let rule = self
            .0
            .iter()
            .find(|(k, _)| *k == "LineSpacingRule")
            .map(|x| x.1 as i32);
        for &(name, v) in &self.0 {
            if name == "LineSpacing" && !matches!(rule, Some(3..=5)) {
                continue;
            }
            if p.float(name).is_ok_and(|now| (now - v).abs() > 0.02) {
                let _ = p.put(
                    name,
                    if name.ends_with("Rule") || name.ends_with("Auto") {
                        (v as i32).into()
                    } else {
                        (v as f32).into()
                    },
                );
            }
        }
    }
}
pub(super) fn bookmark(doc: &App, range: &App) -> Result<String> {
    let name = format!(
        "{PREFIX}{:x}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    doc.child("Bookmarks")?
        .method("Add", vec![name.as_str().into(), range.0.clone().into()])?;
    Ok(name)
}
fn valid_name(s: &str) -> bool {
    s.starts_with(PREFIX)
        && s.len() < 40
        && s.len() > PREFIX.len()
        && s[PREFIX.len()..].bytes().all(|c| c.is_ascii_hexdigit())
}
fn refs(doc: &App) -> Result<Vec<Value>> {
    let books = doc.child("Bookmarks")?;
    let mut list = Vec::new();
    for i in 1..=books.int("Count")? {
        let b = books.item(i)?;
        let name = b.string("Name")?;
        if !valid_name(&name) {
            continue;
        }
        let range = b.child("Range")?;
        let text = range.string("Text")?;
        if text.trim().is_empty() || text.chars().count() > 40 || text.contains(char::is_control) {
            continue;
        }
        list.push(json!({"key":name,"label":text,"pos":range.int("Start")?}));
    }
    list.sort_by_key(|r| r["pos"].as_i64());
    Ok(list)
}
fn cite(app: &App, doc: &App, key: &str, label: &str) -> Result<()> {
    ensure!(
        valid_name(key)
            && refs(doc)?
                .iter()
                .any(|r| r["key"] == key && r["label"] == label),
        "编号已变动，请重新打开引用列表"
    );
    let sel = app.child("Selection")?;
    let range = sel.child("Range")?;
    ensure!(
        range.int("Start")? == range.int("End")?
            && range.int("StoryType")? == 1
            && range.child("OMaths")?.int("Count")? == 0,
        "请在正文中单击引用位置，不要选中内容或公式"
    );
    let pos = range.int("Start")?;
    for r in refs(doc)? {
        let start = r["pos"].as_i64().unwrap() as i32;
        let end = start + r["label"].as_str().unwrap().encode_utf16().count() as i32;
        ensure!(pos < start || pos >= end, "请把光标移到编号之外");
    }
    let text = format!("{key} \\h");
    let inserted = doc.child("Fields")?.method(
        "Add",
        vec![
            range.0.clone().into(),
            3i32.into(),
            text.as_str().into(),
            false.into(),
        ],
    )?;
    let field = App(IDispatch::try_from(&inserted)?);
    field.method("Update", vec![])?;
    let end = field.child("Result")?.int("End")?;
    let _ = sel.set_range(end + 1, end + 1);
    Ok(())
}
fn mark(app: &App, doc: &App) -> Result<()> {
    let r = app.child("Selection")?.child("Range")?;
    let text = r.string("Text")?;
    let start = r.int("Start")?;
    let end = r.int("End")?;
    ensure!(
        start < end
            && r.int("StoryType")? == 1
            && r.child("OMaths")?.int("Count")? == 0
            && r.child("Fields")?.int("Count")? == 0
            && text.chars().count() <= 40
            && text.chars().any(|c| c.is_ascii_digit())
            && !text.contains(char::is_control),
        "请先只选中编号文字，如（2-1），不要包含公式、制表符或段落标记"
    );
    for existing in refs(doc)? {
        let pos = existing["pos"].as_i64().unwrap() as i32;
        ensure!(
            end <= pos
                || start >= pos + existing["label"].as_str().unwrap().encode_utf16().count() as i32,
            "这个编号已标记"
        );
    }
    bookmark(doc, &r)?;
    Ok(())
}
fn refresh(doc: &App) -> Result<i32> {
    let fields = doc.child("Fields")?;
    let entries = refs(doc)?;
    let mut count = 0;
    for i in (1..=fields.int("Count")?).rev() {
        let fld = fields.item(i)?;
        if fld.int("Type")? != 3 {
            continue;
        }
        let code = fld.child("Code")?.string("Text")?;
        let mut parts = code.split_whitespace();
        if !parts.next().is_some_and(|s| s.eq_ignore_ascii_case("REF")) {
            continue;
        }
        let name = parts.next().unwrap_or("").trim_matches('"');
        if !entries.iter().any(|e| e["key"] == name) || fld.boolean("Locked").unwrap_or(false) {
            continue;
        }
        fld.method("Update", vec![])?;
        count += 1;
    }
    Ok(count)
}
fn format_all(app: &App, doc: &App, count: i32, s: &Style) -> Result<i32> {
    let equations = doc.child("Content")?.child("OMaths")?;
    ensure!(
        count > 0 && count == equations.int("Count")?,
        "公式数量变化，请重新检查"
    );
    let mut done = 0;
    for i in 1..=count {
        ensure!(
            app.child("ActiveDocument")?
                .0
                .cast::<windows::core::IUnknown>()?
                == doc.0.cast::<windows::core::IUnknown>()?,
            "当前文档已切换，已停止"
        );
        let r = equations.item(i)?.child("Range")?;
        let spacing = Spacing::read(&r);
        let f = r.child("Font")?;
        let result = (|| -> Result<()> {
            f.put("Name", s.font.as_str().into())?;
            f.put("Size", (s.pt as f32).into())?;
            f.put("Color", s.bgr().into())?;
            Ok(())
        })();
        spacing.restore(&r);
        result
            .with_context(|| format!("已处理 {done} 个，第 {i} 个未完成，请检查保护状态或撤销"))?;
        done += 1;
    }
    Ok(done)
}
pub fn clear() {
    REVIEW.with(|s| s.borrow_mut().take());
}
pub fn handle(req: &Value, pt: u32) -> Result<Value> {
    let app = App::connect(match req["target"].as_str() {
        Some("word") => false,
        Some("wps") => true,
        _ => anyhow::bail!("请先选择 Word 或 WPS"),
    })?;
    let doc = app.child("ActiveDocument")?;
    let name = doc.string("Name")?;
    ensure!(req["expected"] == name, "当前文档已切换，请重新打开此窗口");
    let id = doc.0.cast::<windows::core::IUnknown>()?;
    let count = doc.child("Content")?.child("OMaths")?.int("Count")?;
    let op = req["op"].as_str().context("请选择论文工具")?;
    if op == "inspect" {
        let entries = refs(&doc)?;
        REVIEW.with(|s| *s.borrow_mut() = Some((id, count)));
        return Ok(
            json!({"paper":true,"entries":entries,"count":count,"name":name,"readOnly":doc.boolean("ReadOnly")?}),
        );
    }
    ensure!(
        REVIEW.with(|s| s
            .borrow()
            .as_ref()
            .is_some_and(|(d, c)| *d == id && *c == count)),
        "目标文档或公式数量已变动，请重新检查"
    );
    ensure!(!doc.boolean("ReadOnly")?, "文档只读");
    let undo = app.child("UndoRecord").ok().filter(|u| {
        u.method("StartCustomRecord", vec!["轻公式 · 论文工具".into()])
            .is_ok()
    });
    let result = (|| -> Result<String> {
        Ok(match op {
            "mark" => {
                mark(&app, &doc)?;
                "已标记编号。请在正文中单击引用位置，再打开论文工具。".into()
            }
            "cite" => {
                cite(
                    &app,
                    &doc,
                    req["key"].as_str().context("未选择编号")?,
                    req["label"].as_str().context("编号为空")?,
                )?;
                "已插入公式交叉引用".into()
            }
            "update" => format!("已更新 {} 处公式引用", refresh(&doc)?),
            "batch" => {
                ensure!(req["count"] == count, "请确认公式数量");
                let s = Style::from_request(req, pt)?;
                format!(
                    "已统一 {} 个原生公式的格式",
                    format_all(&app, &doc, count, &s)?
                )
            }
            _ => anyhow::bail!("操作不支持"),
        })
    })();
    if let Some(u) = undo {
        let _ = u.method("EndCustomRecord", vec![]);
    }
    clear();
    Ok(json!({"paper":true,"done":result?}))
}

#[cfg(feature = "checks")]
pub(super) fn verify(app: &App, doc: &App) -> Result<()> {
    let books = refs(doc)?;
    ensure!(books.len() == 1, "bookmarks {books:?}");
    let key = books[0]["key"].as_str().unwrap();
    let sel = app.child("Selection")?;
    sel.set_range(0, 0)?;
    cite(app, doc, key, "（2-1）").context("cite")?;
    let fields = doc.child("Fields")?;
    ensure!(
        fields.int("Count")? == 1 && fields.item(1)?.child("Result")?.string("Text")? == "（2-1）",
        "REF result not correct"
    );
    ensure!(refresh(doc)? == 1, "REF update failed");
    println!("PASS native bookmark and REF field");
    let before = doc.child("Content")?.string("Text")?;
    let bookmarked = refs(doc)?;
    let style = Style::from_request(&json!({"font":"Cambria Math","color":"#1956A8"}), 16)?;
    let fmt = doc.child("Content")?.child("ParagraphFormat")?;
    fmt.put("LineSpacingRule", 4i32.into())?;
    fmt.put("LineSpacing", 25f32.into())?;
    let text_range = App(IDispatch::try_from(
        &doc.method("Range", vec![0i32.into(), 1i32.into()])?,
    )?);
    let old = text_range.child("Font")?.int("Color")?;
    ensure!(format_all(app, doc, 6, &style)? == 6, "batch count");
    ensure!(
        before == doc.child("Content")?.string("Text")? && refs(doc)? == bookmarked,
        "content changed"
    );
    let eq = doc
        .child("OMaths")?
        .item(6)?
        .child("Range")?
        .child("Font")?;
    ensure!(
        eq.int("Color")? == style.bgr() && eq.float("Size")? == 16.0,
        "wrong format {} {}",
        eq.int("Color")?,
        eq.float("Size")?
    );
    ensure!(
        text_range.child("Font")?.int("Color")? == old
            && fmt.int("LineSpacingRule")? == 4
            && (fmt.float("LineSpacing")? - 25.).abs() < 0.05,
        "text or spacing changed"
    );
    println!("PASS 6 equation ranges, color, font size, fixed spacing and surrounding text");
    let end = doc.child("Content")?.int("End")? - 1;
    sel.set_range(end, end)?;
    sel.method("TypeText", vec!["  (4-2)".into()])?;
    let last = doc.child("Content")?.int("End")? - 1;
    sel.set_range(last - 5, last)?;
    mark(app, doc)?;
    ensure!(
        refs(doc)?.len() == 2 && mark(app, doc).is_err(),
        "mark old number"
    );
    println!("PASS manual bookmark and duplicate guard");
    Ok(())
}
