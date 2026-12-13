use crate::{math, office, output};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
pub fn run(req: &Value) -> Result<()> {
    ensure!(req["error"].is_null(), "JS error: {}", req["error"]);
    let items = req["templates"].as_array().context("templates missing")?;
    ensure!(items.len() == 192, "template count {}", items.len());
    for (i, item) in items.iter().enumerate() {
        let xml = math::document_xml(item.as_str().context("missing MathML")?, 12)
            .with_context(|| format!("template {i}"))?;
        roxmltree::Document::parse(&xml)?;
    }
    println!("PASS {} templates, OMML structure parsed", items.len());
    let docs: Vec<_> = req["examples"]
        .as_array()
        .context("examples")?
        .iter()
        .map(|s| math::docx(s.as_str().unwrap_or_default(), 12))
        .collect::<Result<_>>()?;
    ensure!(docs.len() == 5, "unexpected example count");
    let image = output::image(req["image"].as_str().context("PNG")?)?;
    let dib = output::dib(&image)?;
    ensure!(dib.len() > 200, "empty clipboard DIB");
    println!("PASS PNG {} bytes, DIB {} bytes", image.len(), dib.len());
    let tmp = std::env::current_exe()?.parent().unwrap().to_owned();
    std::fs::write(tmp.join("sample.png"), image)?;
    for (i, doc) in docs.iter().enumerate() {
        std::fs::write(tmp.join(format!("example-{i}.docx")), doc)?;
    }
    if std::env::var_os("CHECK_OFFICE").is_some() {
        let mut failed = false;
        for wps in [true, false] {
            let label = if wps { "WPS" } else { "Word" };
            match office::verify(wps, &docs) {
                Ok(report) => println!("PASS {label} {report}"),
                Err(e) => {
                    failed = true;
                    eprintln!("FAIL {label}: {e:#}");
                }
            }
        }
        ensure!(!failed, "Office roundtrip failure");
    }
    println!("ALL CHECKS PASSED");
    Ok(())
}
