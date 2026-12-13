//! Convert a single Office Math range back to editable LaTeX.
use anyhow::{bail, ensure, Context, Result};
use roxmltree::{Document, Node};
const M: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
fn attr<'a>(n: Node<'a, '_>, key: &str, default: &'a str) -> &'a str {
    n.children()
        .filter(|p| p.tag_name().name().ends_with("Pr"))
        .flat_map(|p| p.children())
        .find(|p| p.has_tag_name((M, key)))
        .and_then(|p| p.attribute((M, "val")))
        .unwrap_or(default)
}
fn escaped(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '{' | '}' | '%' | '&' | '#' | '$' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '\\' => out.push_str(r"\backslash "),
            '^' => out.push_str(r"\hat{}"),
            '~' => out.push_str(r"\sim "),
            '−' => out.push('-'),
            '×' => out.push_str(r"\times "),
            '÷' => out.push_str(r"\div "),
            '±' => out.push_str(r"\pm "),
            '≤' => out.push_str(r"\le "),
            '≥' => out.push_str(r"\ge "),
            '≠' => out.push_str(r"\ne "),
            '∞' => out.push_str(r"\infty "),
            '→' => out.push_str(r"\to "),
            '∂' => out.push_str(r"\partial "),
            'π' => out.push_str(r"\pi "),
            '\u{2009}' => out.push_str(r"\,"),
            '\u{2003}' => out.push_str(r"\quad "),
            '\u{2061}' | '\u{200b}' => (),
            _ => out.push(c),
        }
    }
    out
}
fn node(n: Node, depth: usize) -> Result<String> {
    ensure!(depth < 90, "公式嵌套过深");
    let tag = n.tag_name().name();
    let kids = || {
        n.children()
            .filter(|p| p.tag_name().namespace() == Some(M) && !p.tag_name().name().ends_with("Pr"))
    };
    let child = |name: &str| -> Result<String> {
        match kids().find(|p| p.tag_name().name() == name) {
            Some(c) => node(c, depth + 1),
            None => Ok(String::new()),
        }
    };
    let join = |sep: &str| -> Result<String> {
        Ok(kids()
            .map(|c| node(c, depth + 1))
            .collect::<Result<Vec<_>>>()?
            .join(sep))
    };
    let sub = |name: &str, op: char| -> Result<String> {
        let a = child(name)?;
        Ok(if a.is_empty() {
            String::new()
        } else {
            format!("{op}{{{a}}}")
        })
    };
    let e = || child("e");
    Ok(match tag {
        "oMath" | "num" | "den" | "e" | "sub" | "sup" | "deg" | "lim" | "fName" | "box" => {
            join("")?
        }
        "r" => {
            let mut s = String::new();
            for p in n.children().filter(|c| c.has_tag_name((M, "t"))) {
                s += &escaped(p.text().unwrap_or(""));
            }
            if n.descendants().any(|p| p.has_tag_name((M, "nor"))) {
                format!(r"\text{{{s}}}")
            } else if let Some(cmd) = match attr(n, "scr", "") {
                "double-struck" => Some("mathbb"),
                "fraktur" => Some("mathfrak"),
                "script" => Some("mathcal"),
                _ => match attr(n, "sty", "") {
                    "b" => Some("mathbf"),
                    "bi" => Some("boldsymbol"),
                    "p" if s.chars().all(|c| c.is_ascii_alphabetic()) => Some("mathrm"),
                    _ => None,
                },
            } {
                format!("\\{cmd}{{{s}}}")
            } else {
                s
            }
        }
        "f" => format!(
            "\\{}{{{}}}{{{}}}",
            if attr(n, "type", "bar") == "noBar" {
                "binom"
            } else {
                "frac"
            },
            child("num")?,
            child("den")?
        ),
        "rad" => {
            let d = child("deg")?;
            if d.is_empty() {
                format!(r"\sqrt{{{}}}", e()?)
            } else {
                format!(r"\sqrt[{d}]{{{}}}", e()?)
            }
        }
        "sSub" | "sSup" | "sSubSup" => {
            format!("{{{}}}{}{}", e()?, sub("sub", '_')?, sub("sup", '^')?)
        }
        "sPre" => format!("{{}}{}{}{{{}}}", sub("sub", '_')?, sub("sup", '^')?, e()?),
        "limLow" | "limUpp" => format!(
            "{{{}}}{}",
            e()?,
            sub("lim", if tag == "limLow" { '_' } else { '^' })?
        ),
        "func" => format!("{} {}", child("fName")?, e()?),
        "bar" | "groupChr" | "acc" => {
            let top = attr(n, "pos", "top") == "top";
            let cmd = match tag {
                "bar" => {
                    if top {
                        "overline"
                    } else {
                        "underline"
                    }
                }
                "groupChr" => {
                    if top {
                        "overbrace"
                    } else {
                        "underbrace"
                    }
                }
                _ => match attr(n, "chr", "̂") {
                    "̂" | "ˆ" | "^" => "hat",
                    "⃗" | "→" => "vec",
                    "̃" | "~" => "tilde",
                    "̇" => "dot",
                    "̈" => "ddot",
                    "̌" => "check",
                    "̅" => "bar",
                    "́" => "acute",
                    _ => bail!("暂不支持这个重音符号"),
                },
            };
            format!("\\{cmd}{{{}}}", e()?)
        }
        "d" => {
            let fence = |v: &str| {
                if v.is_empty() {
                    ".".to_owned()
                } else {
                    escaped(v)
                }
            };
            format!(
                r"\left{}{}\right{} ",
                fence(attr(n, "begChr", "(")),
                join(&escaped(attr(n, "sepChr", "|")))?,
                fence(attr(n, "endChr", ")"))
            )
        }
        "nary" => {
            let cmd = match attr(n, "chr", "∫") {
                "∑" => "sum",
                "∏" => "prod",
                "∐" => "coprod",
                "∫" => "int",
                "∬" => "iint",
                "∭" => "iiint",
                "∮" => "oint",
                "⋃" => "bigcup",
                "⋂" => "bigcap",
                "⋁" => "bigvee",
                "⋀" => "bigwedge",
                "⨁" => "bigoplus",
                "⨂" => "bigotimes",
                _ => bail!("无法还原该运算符"),
            };
            format!(
                "\\{cmd}{}{} {{{}}}",
                sub("sub", '_')?,
                sub("sup", '^')?,
                e()?
            )
        }
        "m" => format!(r"\begin{{matrix}}{}\end{{matrix}}", join(r"\\")?),
        "mr" => join("&")?,
        "eqArr" => format!(r"\begin{{aligned}}{}\end{{aligned}}", join(r"\\")?),
        _ => bail!("暂不支持编辑此公式结构（{tag}）"),
    })
}
pub fn parse(xml: &str) -> Result<(String, String)> {
    ensure!(xml.len() < 20_000_000, "公式范围过大");
    let doc = Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            nodes_limit: 200000,
            ..Default::default()
        },
    )?;
    let mut all = doc.descendants().filter(|n| n.has_tag_name((M, "oMath")));
    let math = all.next().context("请选中一个 Word 或 WPS 原生公式")?;
    ensure!(all.next().is_none(), "一次只能读取一个公式");
    let latex = node(math, 0)?.trim().to_string();
    ensure!(
        !latex.is_empty() && latex.len() < 50000,
        "公式为空或内容过长"
    );
    Ok((latex, xml[math.range()].to_owned()))
}
#[test]
fn restore() {
    let xml=crate::math::document_xml(r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><msub><mi>x</mi><mi>i</mi></msub><mroot><mi>y</mi><mn>3</mn></mroot></mfrac></math>"#,12).unwrap();
    assert_eq!(parse(&xml).unwrap().0, r"\frac{{x}_{i}}{\sqrt[3]{y}}");
    assert!(parse("<p/>").is_err());
}
