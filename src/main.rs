#![cfg_attr(not(feature = "checks"), windows_subsystem = "windows")]
#[cfg(feature = "checks")]
mod checks;
mod desktop;
mod math;
mod office;
mod output;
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
        "docx" | "insert" => {
            let bytes = math::docx(field("math")?, size)?;
            if action == "docx" {
                output::save(hwnd, "docx", &bytes)?;
                ok("已导出可编辑 DOCX")
            } else {
                let wps = match field("target")? {
                    "wps" => true,
                    "word" => false,
                    _ => bail!("请在左下角选择 Word 或 WPS 文字。"),
                };
                let app = office::App::connect(wps)?;
                let name = app.insert(
                    &bytes,
                    req["expected"]
                        .as_str()
                        .context("请切回文档单击插入位置，再返回轻公式。")?,
                )?;
                ok(&format!("已插入 {name}，可在文档中直接编辑"))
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
                w!("轻公式 3.0"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}
