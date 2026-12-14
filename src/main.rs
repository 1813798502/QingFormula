#![cfg_attr(not(feature = "checks"), windows_subsystem = "windows")]
mod capture;
#[cfg(feature = "checks")]
mod checks;
mod desktop;
mod math;
mod models;
mod office;
mod output;
mod readmath;
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use windows::{
    core::{w, HSTRING},
    Win32::{Foundation::HWND, UI::WindowsAndMessaging::*},
};

fn handle(hwnd: HWND, req: &Value, hotkey: bool) -> Result<Value> {
    let field = |key: &str| req[key].as_str().context("缺少必要参数");
    let action = field("action")?;
    let ok = |msg: &str| json!({"msg":msg,"ok":true,"hotkey":hotkey});
    let size = req["size"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(12);
    Ok(match action {
        "mini" => desktop::mini(hwnd, req["enabled"] == true, req["pin"] == true)?,
        "capture" => match capture::start(hwnd) {
            Ok(image) => json!({"capture":true,"image":image}),
            Err(e) => json!({"capture":true,"error":format!("{e:#}")}),
        },
        "modelList" | "modelInstall" | "modelRemove" | "modelCancel" => models::handle(hwnd, req)
            .unwrap_or_else(|e| json!({"models":true,"error":format!("{e:#}")})),
        "ready" => {
            let current = |wps| office::App::connect(wps).and_then(|a| a.name()).ok();
            json!({"targets":true,"word":current(false),"wps":current(true),"hotkey":hotkey})
        }
        "pin" => {
            let after = if req["pin"] == true {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            };
            unsafe {
                SetWindowPos(
                    hwnd,
                    Some(after),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                )?;
            }
            Value::Null
        }
        "copy" => {
            output::copy_text(hwnd, field("latex")?)?;
            ok("已复制 LaTeX")
        }
        "png" | "savepng" => {
            let img = output::image(field("image")?)?;
            if action == "png" {
                output::copy_png(hwnd, &img)?;
                ok("已复制高清图片，回到文档按 Ctrl + V 粘贴")
            } else {
                output::save(hwnd, "png", &img)?;
                ok("已导出透明 PNG")
            }
        }
        "paper" => office::paper::handle(req, size)
            .unwrap_or_else(|e| json!({"paper":true,"error":format!("{e:#}")})),
        "docx" | "insert" | "read" | "replace" => {
            let style = math::Style::from_request(req, size)?;
            let number = req["number"].as_str();
            if action == "docx" {
                let bytes = math::styled(field("math")?, &style, number, 8306)?;
                output::save(hwnd, "docx", &bytes)?;
                json!({"ok":true,"msg":"已导出可编辑 DOCX","numbered":number.is_some()})
            } else {
                let wps = match field("target")? {
                    "wps" => true,
                    "word" => false,
                    _ => bail!("请在左下角选择 Word 或 WPS 文字。"),
                };
                let app = office::App::connect(wps)?;
                if action == "read" {
                    let doc = app.name()?;
                    anyhow::ensure!(doc == field("expected")?, "文档已切换，请重新读取");
                    return Ok(json!({"read":app.read()?,"doc":doc,"target":field("target")?}));
                }
                let bytes = math::styled(
                    field("math")?,
                    &style,
                    number,
                    if number.is_some() { app.width() } else { 8306 },
                )?;
                let name = app.write(
                    &bytes,
                    req["expected"]
                        .as_str()
                        .context("请切回文档单击插入位置，再返回轻公式。")?,
                    action == "replace",
                    number,
                )?;
                if action == "replace" {
                    json!({"msg":format!("已替换 {name} 中的原公式"),"ok":true,"replaced":true})
                } else {
                    json!({"msg":format!("已插入 {name}，可在文档中直接编辑"),"ok":true,"numbered":number.is_some()})
                }
            }
        }
        _ => bail!("未识别的操作"),
    })
}

fn main() {
    if let Err(e) = desktop::run() {
        let msg = format!("启动失败，请完整解压到本地磁盘并检查 WebView2。\n{e:#}");
        if cfg!(feature = "checks") {
            eprintln!("{msg}");
            std::process::exit(1);
        }
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(msg),
                w!("轻公式 3.2"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}
