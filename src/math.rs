//! Convert the presentation MathML emitted by MathJax into native Office math.
use anyhow::{bail, ensure, Context, Result};
use roxmltree::{Document, Node};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

const NS: &str = "http://www.w3.org/1998/Math/MathML";
const TYPES: &str = r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
const RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn prop(name: &str, val: &str) -> String {
    format!(r#"<m:{name} m:val="{}"/>"#, xml(val))
}
fn kids<'a, 'b>(n: Node<'a, 'b>) -> Vec<Node<'a, 'b>> {
    n.children().filter(Node::is_element).collect()
}
fn kind<'a, 'b: 'a>(n: Node<'a, 'b>) -> &'a str {
    n.tag_name().name()
}
fn text<'a, 'b: 'a>(n: Node<'a, 'b>) -> &'a str {
    n.text().unwrap_or_default()
}
pub struct Style {
    pub pt: u32,
    pub font: String,
    pub color: String,
}
impl Style {
    pub fn from_request(req: &serde_json::Value, pt: u32) -> Result<Self> {
        let font = req["font"].as_str().unwrap_or("Cambria Math").trim();
        let color = req["color"]
            .as_str()
            .unwrap_or("#000000")
            .trim_start_matches('#');
        ensure!(
            (6..=72).contains(&pt)
                && !font.is_empty()
                && font.encode_utf16().count() < 64
                && !font.contains(char::is_control),
            "请核对字体和字号"
        );
        ensure!(
            color.len() == 6 && color.bytes().all(|x| x.is_ascii_hexdigit()),
            "颜色格式不正确"
        );
        Ok(Self {
            pt,
            font: font.into(),
            color: color.to_ascii_uppercase(),
        })
    }
    pub fn bgr(&self) -> i32 {
        (u32::from_str_radix(&self.color, 16).unwrap().swap_bytes() >> 8) as i32
    }
}
struct Converter {
    half_points: u32,
    font: String,
    color: String,
}

impl Converter {
    fn run(&self, s: &str, variant: &str, literal: bool) -> String {
        if s.is_empty() {
            return String::new();
        }
        let mut pr = String::new();
        if literal {
            pr.push_str("<m:nor/>")
        }
        if matches!(
            variant,
            "double-struck" | "script" | "fraktur" | "sans-serif"
        ) {
            pr += &prop("scr", variant);
        }
        if !literal {
            pr += &prop(
                "sty",
                match variant {
                    "italic" => "i",
                    "bold" => "b",
                    "bold-italic" => "bi",
                    _ => "p",
                },
            );
        }
        format!(
            r#"<m:r><m:rPr>{pr}</m:rPr><w:rPr><w:rFonts w:ascii="{0}" w:hAnsi="{0}" w:eastAsia="{0}" w:cs="{0}"/><w:color w:val="{1}"/><w:sz w:val="{2}"/></w:rPr><m:t xml:space="preserve">{3}</m:t></m:r>"#,
            self.font,
            self.color,
            self.half_points,
            xml(s)
        )
    }
    fn sequence(&self, items: &[Node]) -> Result<String> {
        let mut out = String::new();
        let mut iter = items.iter().copied().peekable();
        while let Some(n) = iter.next() {
            let k = kind(n);
            let low = matches!(k, "munder" | "munderover" | "msub" | "msubsup");
            let high = matches!(k, "mover" | "munderover" | "msup" | "msubsup");
            let op = if low || high {
                n.first_element_child().context("缺少公式主体")?
            } else {
                n
            };
            let sym = text(op);
            if kind(op) != "mo" || sym.chars().count() != 1 || !"∑∏∐∫∬∭∮∯∰⋃⋂⋁⋀⨁⨂".contains(sym)
            {
                out += &self.node(n)?;
                continue;
            }
            let args = kids(n);
            let arg = |i: usize| self.node(*args.get(i).context("缺少上下限")?);
            let sub = if low { arg(1)? } else { String::new() };
            let sup = if high {
                arg(1 + low as usize)?
            } else {
                String::new()
            };
            let body = if iter.peek().is_some_and(|a| {
                matches!(
                    kind(*a),
                    "mi" | "mn" | "mrow" | "mfrac" | "msqrt" | "msup" | "msub" | "msubsup"
                )
            }) {
                self.node(iter.next().unwrap())?
            } else {
                String::new()
            };
            let loc = if matches!(k, "munder" | "mover" | "munderover") {
                "undOvr"
            } else {
                "subSup"
            };
            out += &format!(
                r#"<m:nary><m:naryPr><m:chr m:val="{sym}"/><m:limLoc m:val="{loc}"/><m:grow m:val="1"/><m:subHide m:val="{}"/><m:supHide m:val="{}"/></m:naryPr><m:sub>{sub}</m:sub><m:sup>{sup}</m:sup><m:e>{body}</m:e></m:nary>"#,
                !low as u8, !high as u8
            );
        }
        Ok(out)
    }
    fn node(&self, n: Node) -> Result<String> {
        let k = kind(n);
        let a = kids(n);
        let at = |i: usize| self.node(*a.get(i).context("请补全公式的空格")?);
        let result=match k{
        "mi"|"mn"|"mo"|"mtext"|"ms"=>{
            let t=text(n).replace(['\u{2061}','\u{2062}','\u{2063}'],"");
            let italic=k=="mi"&&t.chars().count()==1&&t.starts_with(char::is_alphabetic);
            let v=n.ancestors().find_map(|p|p.attribute("mathvariant")).unwrap_or(if italic{"italic"}else{"normal"});
            self.run(&t,v,k=="mtext")
        }
        "mspace"=>match n.attribute("width").unwrap_or(""){
            s if s.starts_with('-')=>String::new(),"1em"=>self.run("\u{2003}","normal",false),_=>self.run("\u{2009}","normal",false)
        },
        "mrow"|"math"|"mstyle"|"mpadded"|"mtd"=>{
            if a.len()>=2{
                let (l,r)=(a[0],a[a.len()-1]);
                if kind(l)=="mo"&&kind(r)=="mo"&&((l.attribute("data-mjx-texclass")==Some("OPEN")&&r.attribute("data-mjx-texclass")==Some("CLOSE"))||(l.attribute("fence")==Some("true")&&r.attribute("fence")==Some("true"))){
                    return Ok(format!("<m:d><m:dPr>{}{}</m:dPr><m:e>{}</m:e></m:d>",prop("begChr",text(l)),prop("endChr",text(r)),self.sequence(&a[1..a.len()-1])?))
                }
            }
            self.sequence(&a)?
        }
        "semantics"=>at(0)?,
        "mfrac"=>{
            let typ=if matches!(n.attribute("linethickness"),Some("0"|"0px"|"0em"|"0pt")){"noBar"}else{"bar"};
            format!("<m:f><m:fPr>{}</m:fPr><m:num>{}</m:num><m:den>{}</m:den></m:f>",prop("type",typ),at(0)?,at(1)?)
        }
        "msqrt"|"mroot"=>{
            let (degree,body)=if k=="msqrt"{(String::new(),self.sequence(&a)?)}else{(at(1)?,at(0)?)};
            format!(r#"<m:rad><m:radPr><m:degHide m:val="{}"/></m:radPr><m:deg>{degree}</m:deg><m:e>{body}</m:e></m:rad>"#,degree.is_empty() as u8)
        }
        "msub"=>format!("<m:sSub><m:e>{}</m:e><m:sub>{}</m:sub></m:sSub>",at(0)?,at(1)?),
        "msup"=>format!("<m:sSup><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup>",at(0)?,at(1)?),
        "msubsup"=>format!("<m:sSubSup><m:e>{}</m:e><m:sub>{}</m:sub><m:sup>{}</m:sup></m:sSubSup>",at(0)?,at(1)?,at(2)?),
        "munderover"=>format!("<m:limUpp><m:e><m:limLow><m:e>{}</m:e><m:lim>{}</m:lim></m:limLow></m:e><m:lim>{}</m:lim></m:limUpp>",at(0)?,at(1)?,at(2)?),
        "mover"|"munder"=>{
            let top=k=="mover";let pos=if top{"top"}else{"bot"};
            let mark=*a.get(1).context("缺少标记")?;
            let sym=if kind(mark)=="mo"{text(mark)}else{""};
            let base=at(0)?;
            match sym{
                "¯"|"‾"|"_"|"―"|"\u{0332}"|"\u{0305}"=>format!("<m:bar><m:barPr>{}</m:barPr><m:e>{base}</m:e></m:bar>",prop("pos",pos)),
                "⏞"|"⏟"|"⏜"|"⏝"=>format!("<m:groupChr><m:groupChrPr>{}{}{}</m:groupChrPr><m:e>{base}</m:e></m:groupChr>",prop("chr",sym),prop("pos",pos),prop("vertJc",if top{"bot"}else{"top"})),
                s if top&&s.chars().count()==1=>{
                    let c=match s{"^"|"ˆ"=>"\u{0302}","~"|"˜"=>"\u{0303}","˙"=>"\u{0307}","¨"=>"\u{0308}","→"=>"\u{20d7}","ˇ"=>"\u{030c}","´"=>"\u{0301}",_=>s};
                    format!("<m:acc><m:accPr>{}</m:accPr><m:e>{base}</m:e></m:acc>",prop("chr",c))
                }
                _=>{let tag=if top{"limUpp"}else{"limLow"};format!("<m:{tag}><m:e>{base}</m:e><m:lim>{}</m:lim></m:{tag}>",at(1)?)}
            }
        }
        "mtable"=>{
            let rows:Vec<_>=a.into_iter().map(kids).collect();
            let cols=rows.iter().map(Vec::len).max().unwrap_or(0);
            ensure!((1..=63).contains(&cols)&&cols*rows.len()<=16000,"矩阵尺寸超出限制");
            let align=if n.attribute("columnalign").unwrap_or("").starts_with("left"){"left"}else{"center"};
            let mut m=format!(r#"<m:m><m:mPr><m:baseJc m:val="center"/><m:plcHide m:val="1"/><m:mcs><m:mc><m:mcPr><m:count m:val="{cols}"/><m:mcJc m:val="{align}"/></m:mcPr></m:mc></m:mcs></m:mPr>"#);
            for row in rows {
                m+="<m:mr>";
                for i in 0..cols{
                    m+="<m:e>";if let Some(cell)=row.get(i){m+=&self.node(*cell)?;}m+="</m:e>";
                }
                m+="</m:mr>";
            }
            m+"</m:m>"
        }
        _=>bail!("原生公式暂不支持 {k}，请改用高清图片。")
    };
        Ok(result)
    }
}

#[cfg(any(feature = "checks", test))]
pub fn document_xml(input: &str, pt: u32) -> Result<String> {
    styled_xml(input, &Style::from_request(&serde_json::Value::Null, pt)?)
}
fn styled_xml(input: &str, style: &Style) -> Result<String> {
    let pt = style.pt;
    ensure!(
        (6..=72).contains(&pt) && input.len() <= 2_000_000,
        "请检查公式长度和字号"
    );
    let doc = Document::parse_with_options(
        input,
        roxmltree::ParsingOptions {
            nodes_limit: 45000,
            ..Default::default()
        },
    )
    .context("MathML 格式有误")?;
    let root = doc.root_element();
    ensure!(root.has_tag_name((NS, "math")), "请输入数学公式");
    let mut count = 0;
    for n in root.descendants().filter(Node::is_element) {
        count += 1;
        ensure!(
            count <= 16000 && n.ancestors().take(96).count() < 96,
            "公式过于复杂，请拆分"
        );
        ensure!(
            kind(n) != "merror" && n.tag_name().namespace() == Some(NS),
            "请检查公式格式"
        );
    }
    let body = Converter {
        half_points: 2 * pt,
        font: xml(&style.font),
        color: style.color.clone(),
    }
    .node(root)?;
    ensure!(body.contains("<m:t "), "请先输入公式");
    Ok(format!(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><w:body><w:p><m:oMath>{body}</m:oMath></w:p></w:body></w:document>"#
    ))
}
#[cfg(any(feature = "checks", test))]
pub fn docx(input: &str, pt: u32) -> Result<Vec<u8>> {
    with_number(input, pt, None, 8306)
}
#[cfg(any(feature = "checks", test))]
pub fn with_number(input: &str, pt: u32, number: Option<&str>, width: i32) -> Result<Vec<u8>> {
    styled(
        input,
        &Style::from_request(&serde_json::Value::Null, pt)?,
        number,
        width,
    )
}
pub fn styled(input: &str, style: &Style, number: Option<&str>, width: i32) -> Result<Vec<u8>> {
    let mut document = styled_xml(input, style)?;
    if let Some(label) = number {
        ensure!(
            !label.is_empty() && label.chars().count() <= 40 && !label.contains(char::is_control),
            "编号格式不正确"
        );
        let mid = width / 2;
        document=document.replace("<w:p>",&format!(r#"<w:p><w:pPr><w:tabs><w:tab w:val="center" w:pos="{mid}"/><w:tab w:val="right" w:pos="{width}"/></w:tabs><w:ind w:left="0" w:right="0" w:firstLine="0"/><w:jc w:val="left"/></w:pPr><w:r><w:tab/></w:r>"#))
            .replace("</w:p>",&format!(r#"<w:r><w:tab/><w:t>{}</w:t></w:r></w:p>"#,xml(label)));
    }
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in [
        ("[Content_Types].xml", TYPES),
        ("_rels/.rels", RELS),
        ("word/document.xml", &document),
    ] {
        zip.start_file(
            name,
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )?;
        zip.write_all(body.as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    fn wrap(inner: &str) -> String {
        format!(r#"<math xmlns="{NS}">{inner}</math>"#)
    }
    #[test]
    fn fractions_escapes_and_size() {
        let xml = document_xml(
            &wrap("<mfrac><mi>a</mi><mtext>b &amp; c &lt; d</mtext></mfrac>"),
            14,
        )
        .unwrap();
        assert!(
            xml.contains("<m:f>")
                && xml.contains("b &amp; c &lt; d")
                && xml.contains(r#"<w:sz w:val="28"/>"#)
        );
        Document::parse(&xml).unwrap();
    }
    #[test]
    fn reject_invalid_input() {
        for bad in [
            "<math/>",
            "<mi/>",
            "<merror/>",
            "<mfrac><mi>x</mi></mfrac>",
            "<mtable/>",
            "<mover/>",
            "<mo></mo>",
            "<bad/>",
        ] {
            assert!(document_xml(&wrap(bad), 12).is_err(), "{bad}");
        }
        assert!(document_xml("<math><mi>a</mi></math>", 12).is_err());
        assert!(document_xml(&wrap("<mi>x</mi>"), 100).is_err());
        assert!(document_xml(
            &wrap(&format!(
                "{}<mi>a</mi>{}",
                "<mrow>".repeat(98),
                "</mrow>".repeat(98)
            )),
            12
        )
        .is_err());
    }
    #[test]
    fn style_in_native_docx() {
        let style = Style::from_request(
            &serde_json::json!({"color":"#2045a1","font":"Times New Roman"}),
            15,
        )
        .unwrap();
        let input = wrap("<mfrac><mi>x</mi><mn>2</mn></mfrac>");
        let bytes = styled(&input, &style, Some("（2-1）"), 8700).unwrap();
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        z.by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert_eq!(xml.matches(r#"w:ascii="Times New Roman""#).count(), 2);
        assert_eq!(xml.matches(r#"<w:color w:val="2045A1""#).count(), 2);
        assert_eq!(xml.matches(r#"<w:sz w:val="30""#).count(), 2);
        assert!(Style::from_request(&serde_json::json!({"color":"red"}), 12).is_err());
    }
    #[test]
    fn optional_number_escapes_label_and_uses_page_width() {
        let input = wrap("<mi>x</mi>");
        let bytes = with_number(&input, 12, Some("A&B（2-1）"), 9000).unwrap();
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        z.by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        Document::parse(&xml).unwrap();
        assert!(
            xml.contains(r#"w:val="center" w:pos="4500""#)
                && xml.contains(r#"w:val="right" w:pos="9000""#)
                && xml.contains("A&amp;B（2-1）")
        );
        assert!(!document_xml(&input, 12).unwrap().contains("<w:tab"));
        assert!(with_number(&input, 12, Some("bad\nlabel"), 9000).is_err());
    }
    #[test]
    fn package_contains_editable_math() {
        let bytes = docx(
            &wrap("<msqrt><msup><mi>x</mi><mn>2</mn></msup></msqrt>"),
            12,
        )
        .unwrap();
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert_eq!(z.len(), 3);
        let mut s = String::new();
        z.by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut s)
            .unwrap();
        assert!(s.contains("<m:oMath>") && s.contains("<m:rad>") && s.contains("<m:sSup>"));
    }
}
