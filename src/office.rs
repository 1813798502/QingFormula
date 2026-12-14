//! Late-bound Word/WPS automation. Called only on the UI thread (COM STA).
use anyhow::{ensure, Context, Result};
use std::io::Write;
use windows::{
    core::{Interface, BSTR, GUID, HSTRING, PCWSTR},
    Win32::System::{Com::*, Ole::GetActiveObject, Variant::VARIANT as V},
};

pub struct App(IDispatch);
pub mod paper;
struct Snapshot {
    doc: windows::core::IUnknown,
    name: String,
    story: i32,
    start: i32,
    end: i32,
    xml: String,
}
thread_local! {static ORIGINAL:std::cell::RefCell<Option<Snapshot>>=const{std::cell::RefCell::new(None)};}
pub fn forget() {
    paper::clear();
    ORIGINAL.with(|slot| slot.borrow_mut().take());
}
impl App {
    // COM Automation passes its positional arguments right to left.
    fn invoke(&self, name: &str, flags: DISPATCH_FLAGS, mut args: Vec<V>) -> Result<V> {
        let key = HSTRING::from(name);
        let mut id = 0;
        let iid = GUID::zeroed();
        let mut result = V::default();
        args.reverse();
        let mut put = -3i32;
        let mut params = DISPPARAMS {
            cArgs: args.len() as u32,
            rgvarg: args.as_mut_ptr(),
            ..Default::default()
        };
        if flags == DISPATCH_PROPERTYPUT {
            params.cNamedArgs = 1;
            params.rgdispidNamedArgs = &mut put;
        }
        unsafe {
            self.0
                .GetIDsOfNames(&iid, &PCWSTR(key.as_ptr()), 1, 0x400, &mut id)
                .with_context(|| format!("找不到接口 {name}"))?;
            self.0
                .Invoke(
                    id,
                    &iid,
                    0x400,
                    flags,
                    &params,
                    Some(&mut result),
                    None,
                    None,
                )
                .with_context(|| format!("调用 {name} 失败"))?;
        }
        Ok(result)
    }
    fn method(&self, n: &str, a: Vec<V>) -> Result<V> {
        self.invoke(n, DISPATCH_METHOD, a)
    }
    fn get(&self, n: &str) -> Result<V> {
        self.invoke(n, DISPATCH_PROPERTYGET, vec![])
    }
    fn child(&self, n: &str) -> Result<Self> {
        Ok(Self(IDispatch::try_from(&self.get(n)?)?))
    }
    fn string(&self, n: &str) -> Result<String> {
        Ok(BSTR::try_from(&self.get(n)?)?.to_string())
    }
    fn int(&self, n: &str) -> Result<i32> {
        Ok(i32::try_from(&self.get(n)?)?)
    }
    fn boolean(&self, n: &str) -> Result<bool> {
        Ok(bool::try_from(&self.get(n)?)?)
    }
    fn set_range(&self, start: i32, end: i32) -> Result<()> {
        self.method("SetRange", vec![start.into(), end.into()])?;
        Ok(())
    }
    fn prog(wps: bool) -> HSTRING {
        HSTRING::from(if wps {
            "kwps.Application"
        } else {
            "Word.Application"
        })
    }
    pub fn connect(wps: bool) -> Result<Self> {
        let label = if wps { "WPS 文字" } else { "Word" };
        let mut unknown = None;
        unsafe {
            let id = CLSIDFromProgID(&Self::prog(wps))
                .with_context(|| format!("未安装 {label} 或自动化组件不可用"))?;
            GetActiveObject(&id, None, &mut unknown)
                .with_context(|| format!("请打开 {label} 文档，单击插入位置后切回轻公式。"))?;
        }
        let app = Self(unknown.context("无法连接文档")?.cast()?);
        ensure!(
            app.child("Documents")?.int("Count")? > 0 && app.boolean("Visible")?,
            "未检测到可见的 {label} 文档。"
        );
        Ok(app)
    }
    pub fn name(&self) -> Result<String> {
        self.child("ActiveDocument")?.string("Name")
    }
    fn selected(&self) -> Result<(Snapshot, String)> {
        let doc = self.child("ActiveDocument")?;
        let sel = self.child("Selection")?;
        let formulas = sel.child("OMaths")?;
        ensure!(
            formulas.int("Count")? == 1,
            "请在文档中单击或选中一个原生公式。"
        );
        let item = Self(IDispatch::try_from(&formulas.invoke(
            "Item",
            DISPATCH_METHOD | DISPATCH_PROPERTYGET,
            vec![1i32.into()],
        )?)?);
        let range = item.child("Range")?;
        let start = range.int("Start")?;
        let end = range.int("End")?;
        ensure!(
            start < end && sel.int("Start")? >= start && sel.int("End")? <= end,
            "请只选择公式，不要包含周围正文或段落标记。"
        );
        let (latex, xml) = crate::readmath::parse(&range.string("WordOpenXML")?)?;
        Ok((
            Snapshot {
                doc: doc.0.cast()?,
                name: doc.string("FullName")?,
                story: range.int("StoryType")?,
                start,
                end,
                xml,
            },
            latex,
        ))
    }
    pub fn read(&self) -> Result<String> {
        ORIGINAL.with(|slot| slot.borrow_mut().take());
        let (snapshot, latex) = self.selected()?;
        ORIGINAL.with(|slot| *slot.borrow_mut() = Some(snapshot));
        Ok(latex)
    }
    pub fn width(&self) -> i32 {
        let measure = || -> Result<i32> {
            let p = self.child("Selection")?.child("PageSetup")?;
            let points = |k: &str| -> Result<f64> { Ok(f64::try_from(&p.get(k)?)?) };
            Ok(
                ((points("PageWidth")? - points("LeftMargin")? - points("RightMargin")?) * 20.)
                    .round() as i32,
            )
        };
        measure()
            .ok()
            .filter(|w| (2000..=40000).contains(w))
            .unwrap_or(8306)
    }
    #[cfg(feature = "checks")]
    pub fn insert(&self, docx: &[u8], expected: &str) -> Result<String> {
        self.write(docx, expected, false, None)
    }
    pub fn write(
        &self,
        docx: &[u8],
        expected: &str,
        replace: bool,
        number: Option<&str>,
    ) -> Result<String> {
        let mut tmp = tempfile::Builder::new()
            .prefix("QingFormula-")
            .suffix(".docx")
            .tempfile()?;
        tmp.write_all(docx)?;
        let path = tmp.into_temp_path();
        let doc = self.child("ActiveDocument")?;
        let name = doc.string("Name")?;
        ensure!(
            name == expected,
            "目标文档有变化，请切回文档再返回，核对文档名。"
        );
        ensure!(
            !doc.boolean("ReadOnly")?,
            "当前文档为只读，请切换至可编辑文档。"
        );
        let sel = self.child("Selection")?;
        let (start, finish) = if replace {
            ensure!(number.is_none(), "替换公式时保留原编号");
            let (now, _) = self.selected()?;
            ensure!(
                ORIGINAL.with(
                    |slot| slot.borrow().as_ref().is_some_and(|old| old.doc == now.doc
                        && old.name == now.name
                        && old.story == now.story
                        && old.start == now.start
                        && old.end == now.end
                        && old.xml == now.xml)
                ),
                "原公式、文档或选区已改变，请重新读取。"
            );
            (now.start, now.end)
        } else {
            let start = sel.int("Start")?;
            ensure!(
                start == sel.int("End")?,
                "已选中内容，请单击插入位置，避免覆盖选区。"
            );
            ensure!(
                sel.child("OMaths")?.int("Count")? == 0,
                "请将光标移到已有公式之外。"
            );
            if number.is_some() {
                let para = sel.child("Paragraphs")?.child("First")?.child("Range")?;
                ensure!(
                    para.string("Text")? == "\r"
                        && para.int("Start")? == start
                        && para.int("End")? == start + 1,
                    "编号公式请在单独的空白段落插入，以免改变正文排版。"
                );
            }
            (start, start)
        };
        let spacing = paper::Spacing::read(&sel);
        let undo = self.child("UndoRecord").ok().filter(|u| {
            u.method("StartCustomRecord", vec!["插入轻公式".into()])
                .is_ok()
        });
        let result = (|| -> Result<()> {
            if replace {
                sel.set_range(start, finish)?;
            }
            ensure!(
                self.name()? == name && sel.int("Start")? == start && sel.int("End")? == finish,
                "插入位置发生变化，请重试。"
            );
            sel.method("InsertFile", vec![path.to_string_lossy().as_ref().into()])?;
            let end = sel.int("Start")?;
            let range = sel.child("Range")?.child("Duplicate")?;
            range.set_range(start, end)?;
            let formulas = range.child("OMaths")?;
            ensure!(
                formulas.int("Count")? == 1,
                "请核对文档中的插入结果，必要时撤销后改用导出 DOCX。"
            );
            let item = formulas.invoke(
                "Item",
                DISPATCH_METHOD | DISPATCH_PROPERTYGET,
                vec![1i32.into()],
            )?;
            let last = Self(IDispatch::try_from(&item)?)
                .child("Range")?
                .int("End")?;
            // Remove only the paragraph mark contributed by InsertFile.
            let last = if let Some(label) = number {
                last + 1 + label.encode_utf16().count() as i32
            } else {
                last
            };
            if end == last + 1 && last > start {
                range.set_range(last, end)?;
                if range.string("Text")? == "\r" {
                    range.method("Delete", vec![])?;
                    sel.set_range(last, last)?;
                    if sel.child("OMaths")?.int("Count")? > 0 {
                        sel.method("MoveRight", vec![1i32.into(), 1i32.into()])?;
                        if sel.int("Start")? > last {
                            sel.method("MoveLeft", vec![1i32.into(), 1i32.into()])?;
                        }
                        if sel.int("Start")? != last {
                            sel.set_range(last, last)?;
                        }
                    }
                }
            }
            if let Some(label) = number {
                range.set_range(start, last)?;
                ensure!(
                    range.string("Text")?.ends_with(label),
                    "请核对插入的编号，必要时撤销。"
                );
                let fmt = range.child("ParagraphFormat")?;
                for key in ["Alignment", "LeftIndent", "RightIndent", "FirstLineIndent"] {
                    fmt.invoke(key, DISPATCH_PROPERTYPUT, vec![0i32.into()])?;
                }
                let stops = fmt.child("TabStops")?;
                stops.method("ClearAll", vec![])?;
                let pts = self.width() as f32 / 20.;
                for (pos, align) in [(pts / 2., 1i32), (pts, 2i32)] {
                    stops.method("Add", vec![pos.into(), align.into(), 0i32.into()])?;
                }
                // A missing bookmark must not make a successful insertion look like a failure.
                range.set_range(last - label.encode_utf16().count() as i32, last)?;
                let _ = paper::bookmark(&doc, &range);
            }
            Ok(())
        })();
        if result.is_ok() {
            spacing.restore(&sel);
        }
        if let Some(u) = undo {
            let _ = u.method("EndCustomRecord", vec![]);
        }
        result?;
        if replace {
            ORIGINAL.with(|slot| slot.borrow_mut().take());
        }
        Ok(name)
    }
}

#[cfg(feature = "checks")]
pub fn verify(wps: bool, docs: &[Vec<u8>]) -> Result<String> {
    let app = unsafe {
        let id = CLSIDFromProgID(&App::prog(wps))?;
        App(CoCreateInstance(&id, None, CLSCTX_LOCAL_SERVER)?)
    };
    let collection = app.child("Documents")?;
    let initial = collection.int("Count")?;
    let d = App(IDispatch::try_from(&collection.method("Add", vec![])?)?);
    let result = (|| -> Result<String> {
        let name = d.string("Name")?;
        ensure!(app.name()? == name, "Test document inactive");
        let content = d.child("Content")?;
        content.invoke("Text", DISPATCH_PROPERTYPUT, vec!["AB".into()])?;
        let range = App(IDispatch::try_from(
            &d.method("Range", vec![0i32.into(), 2i32.into()])?,
        )?);
        range.method("Select", vec![])?;
        ensure!(
            app.insert(&docs[0], &name).is_err() && d.child("Content")?.string("Text")? == "AB\r",
            "Selection protection failed"
        );
        range.set_range(1, 1)?;
        range.method("Select", vec![])?;
        let para = app.child("Selection")?.child("ParagraphFormat")?;
        para.put("LineSpacingRule", 4i32.into())?;
        para.put("LineSpacing", 26f32.into())?;
        para.put("SpaceAfter", 7f32.into())?;
        for (i, doc) in docs.iter().enumerate() {
            ensure!(app.name()? == name, "Test document inactive");
            if i > 0 {
                app.child("Selection")?
                    .method("TypeText", vec![" + ".into()])?;
            }
            app.insert(doc, &name)?;
        }
        let after = app.child("Selection")?.child("ParagraphFormat")?;
        ensure!(
            after.int("LineSpacingRule")? == 4
                && (after.float("LineSpacing")? - 26.).abs() < 0.1
                && (after.float("SpaceAfter")? - 7.).abs() < 0.1,
            "paragraph spacing changed on insert"
        );
        println!("PASS preserve original paragraph spacing on insert");
        let txt = d.child("Content")?.string("Text")?;
        ensure!(
            txt.starts_with('A') && txt.ends_with("B\r"),
            "Surrounding text changed"
        );
        ensure!(
            d.child("OMaths")?.int("Count")? == docs.len() as i32
                && d.child("Paragraphs")?.int("Count")? == 1,
            "Unexpected math or paragraph count"
        );
        let xml = d.child("Content")?.string("WordOpenXML")?;
        for tag in ["<m:f>", "<m:m>", "<m:rad>", "<m:nary>"] {
            ensure!(xml.contains(tag), "Missing {tag}");
        }
        let item = |i: i32| -> Result<App> {
            Ok(App(IDispatch::try_from(&d.child("OMaths")?.invoke(
                "Item",
                DISPATCH_METHOD | DISPATCH_PROPERTYGET,
                vec![i.into()],
            )?)?)
            .child("Range")?)
        };
        item(1)?.method("Select", vec![])?;
        let original = app.read().context("read first")?;
        ensure!(original.contains(r"\frac"), "expected fraction {original}");
        item(2)?.method("Select", vec![])?;
        ensure!(
            app.write(&docs[1], &name, true, None).is_err(),
            "wrong selection replaced"
        );
        item(1)?.method("Select", vec![])?;
        app.write(&docs[1], &name, true, None).context("replace")?;
        item(1)?.method("Select", vec![])?;
        ensure!(app.read()?.contains(r"\int"), "replacement incorrect");
        let txt = d.child("Content")?.string("Text")?;
        ensure!(
            txt.starts_with('A')
                && txt.ends_with("B\r")
                && d.child("OMaths")?.int("Count")? == 5
                && d.child("Paragraphs")?.int("Count")? == 1,
            "replace damaged surroundings"
        );
        println!("PASS read, stale selection and replace");
        let end = d.child("Content")?.int("End")? - 1;
        range.set_range(end, end)?;
        range.method("Select", vec![])?;
        app.child("Selection")?.method("TypeParagraph", vec![])?;
        let numbered = crate::math::with_number(
            r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi></math>"#,
            12,
            Some("（2-1）"),
            app.width(),
        )?;
        app.write(&numbered, &name, false, Some("（2-1）"))
            .context("numbering")?;
        let text = d.child("Content")?.string("Text")?;
        ensure!(
            text.ends_with("（2-1）\r") && d.child("Paragraphs")?.int("Count")? == 2,
            "numbering paragraphs: {text:?}"
        );
        let xml = d.child("Content")?.string("WordOpenXML")?;
        ensure!(
            xml.contains("w:val=\"center\"") && xml.contains("w:val=\"right\""),
            "numbering tabs"
        );
        println!("PASS numbered equation");
        item(6)?.method("Select", vec![])?;
        app.read()?;
        app.write(&docs[0], &name, true, None)?;
        ensure!(
            d.child("Content")?.string("Text")?.ends_with("（2-1）\r")
                && d.child("Paragraphs")?.int("Count")? == 2,
            "replace damaged number"
        );
        println!("PASS preserved label after re-edit");
        paper::verify(&app, &d)?;
        Ok(format!(
            "{} editable, one paragraph, text & selection protected",
            docs.len()
        ))
    })();
    d.method("Close", vec![0i32.into()])?;
    if initial == 0 && collection.int("Count")? == 0 {
        let _ = app.method("Quit", vec![]);
    }
    result
}
