//! Portable model store. The WebView can choose a source, never a destination or an executable.
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    fs,
    os::windows::{fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        Mutex,
    },
    time::Duration,
};
type FileSpec = (&'static str, u64, &'static str);
const LITE: &[FileSpec] = &[
    (
        "encoder_model_quantized.onnx",
        23895824,
        "7a1a0b2152f4b2fc0ab86ca1de47224724e4198ba237f3d75650175427184d12",
    ),
    (
        "decoder_model_quantized.onnx",
        9294554,
        "e13b85a47701d8a45754a92109eea0e064d167808f34b64e3ee4a58d672d106d",
    ),
    (
        "decoder_with_past_model_quantized.onnx",
        8021211,
        "8c872acc11d0d8dbb7a07f1da49942456c5cdd5c2fda90fdea2b56c7a35af8e1",
    ),
];
const FULL: &[FileSpec] = &[
    (
        "encoder_model.onnx",
        87496990,
        "bd8d5c322792e9ec45793af5569e9748f82a3d728a9e00213dbfc56c1486f37d",
    ),
    (
        "decoder_model.onnx",
        30114937,
        "fd0f92d7a012f3dae41e1ac79421aea0ea888b5a66cb3f9a004e424f82f3daed",
    ),
];
fn spec(id: &str) -> Result<(&'static str, &'static [FileSpec])> {
    Ok(match id {
        "lite" => (
            "allahurodrigues/pix2text-mfr-int8-kv/resolve/5898078734e94d1a83047245e43fe9c8d66ae202",
            LITE,
        ),
        "full" => (
            "breezedeus/pix2text-mfr/resolve/bea257edb2653f2ae413b084f2ac0e8299d08df0",
            FULL,
        ),
        _ => bail!("未知模型"),
    })
}
fn root() -> Result<PathBuf> {
    Ok(std::env::current_exe()?
        .parent()
        .context("程序目录不可用")?
        .join("ui/ocr"))
}
fn safe(dir: &Path) -> Result<()> {
    ensure!(
        dir.is_dir() && fs::symlink_metadata(dir)?.file_attributes() & 0x400 == 0,
        "模型目录不可写或是链接"
    );
    Ok(())
}
#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(
        out: *mut isize,
        name: *const u16,
        provider: *const u16,
        flags: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(handle: isize, flags: u32) -> i32;
    fn BCryptHash(
        handle: isize,
        secret: *const u8,
        len: u32,
        data: *const u8,
        n: u32,
        out: *mut u8,
        size: u32,
    ) -> i32;
}
fn digest(data: &[u8]) -> Result<String> {
    let mut hash = [0u8; 32];
    let mut h = 0;
    unsafe {
        ensure!(
            BCryptOpenAlgorithmProvider(
                &mut h,
                windows::core::w!("SHA256").as_ptr(),
                std::ptr::null(),
                0
            ) == 0,
            "无法打开 SHA-256"
        );
        let rc = BCryptHash(
            h,
            std::ptr::null(),
            0,
            data.as_ptr(),
            data.len() as u32,
            hash.as_mut_ptr(),
            32,
        );
        BCryptCloseAlgorithmProvider(h, 0);
        ensure!(rc == 0, "计算 SHA-256 失败");
    }
    Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
}
fn check(file: &Path, info: &FileSpec) -> Result<()> {
    let m = fs::symlink_metadata(file)?;
    ensure!(
        m.is_file() && m.len() == info.1 && m.file_attributes() & 0x400 == 0,
        "文件大小不符"
    );
    ensure!(
        digest(&fs::read(file)?)? == info.2,
        "文件校验失败，请更换下载源"
    );
    Ok(())
}
static CANCEL: AtomicBool = AtomicBool::new(false);
static DONE: AtomicU64 = AtomicU64::new(0);
static JOB: Mutex<Option<(String, std::thread::JoinHandle<Result<()>>)>> = Mutex::new(None);
fn download(src: &str, dst: &Path, info: &FileSpec, previous: u64) -> Result<()> {
    let curl = PathBuf::from(std::env::var_os("SystemRoot").context("请使用 Windows 10/11")?)
        .join("System32/curl.exe");
    let mut proc = Command::new(curl)
        .creation_flags(0x08000000)
        .args([
            "--disable",
            "--globoff",
            "--fail",
            "--silent",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-redirs",
            "6",
            "--connect-timeout",
            "12",
            "--max-time",
            "600",
            "--speed-time",
            "30",
            "--speed-limit",
            "512",
            "--max-filesize",
            &info.1.to_string(),
            "--output",
        ])
        .arg(dst)
        .arg("--url")
        .arg(format!("{src}/{}", info.0))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Windows curl 不可用，请检查系统组件")?;
    loop {
        let n = fs::metadata(dst).map(|m| m.len()).unwrap_or(0);
        DONE.store(previous + n, Relaxed);
        if CANCEL.load(Relaxed) || n > info.1 {
            let _ = proc.kill();
            let _ = proc.wait();
            bail!("下载已取消或文件超出大小限制");
        }
        if let Some(rc) = proc.try_wait()? {
            ensure!(
                rc.success(),
                "下载失败，请切换下载源或检查网络（{}）",
                rc.code().unwrap_or(-1)
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    check(dst, info)
}
fn validate_url(s: &str) -> Result<()> {
    let rest = s.strip_prefix("https://").context("需要 HTTPS 目录地址")?;
    ensure!(
        !rest.starts_with('/')
            && !rest.is_empty()
            && s.len() < 1600
            && !s.contains(['@', '?', '#', '\\'])
            && !s.contains(char::is_whitespace),
        "请输入无账号、查询参数的 HTTPS 目录地址"
    );
    Ok(())
}
fn pick(hwnd: windows::Win32::Foundation::HWND, id: &str) -> Result<PathBuf> {
    use windows::{
        core::{HSTRING, PCWSTR, PWSTR},
        Win32::UI::Controls::Dialogs::*,
    };
    let mut file = vec![0u16; 32768];
    let first = spec(id)?.1[0].0;
    let filter: Vec<u16> = format!("选择 {first}\0{first}\0\0")
        .encode_utf16()
        .collect();
    let title = HSTRING::from(format!("导入同一目录下的模型文件 · 请选择 {first}"));
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
        ..Default::default()
    };
    ensure!(
        unsafe { GetOpenFileNameW(&mut ofn) }.as_bool(),
        "已取消导入"
    );
    let path = PathBuf::from(String::from_utf16(
        &file[..file.iter().position(|c| *c == 0).unwrap_or(file.len())],
    )?);
    ensure!(
        path.file_name().is_some_and(|s| s == first),
        "请选择 {first}"
    );
    Ok(path.parent().context("模型目录不可用")?.to_owned())
}
fn install(id: &str, source: &str, local: Option<PathBuf>) -> Result<()> {
    install_at(&root()?, id, source, local)
}
fn install_at(base: &Path, id: &str, source: &str, local: Option<PathBuf>) -> Result<()> {
    let (repo, files) = spec(id)?;
    let dir = base.join(id);
    safe(dir.parent().unwrap())?;
    fs::create_dir_all(&dir).context("请将程序放在可写目录")?;
    safe(&dir)?;
    let urls = match source {
        "local" => Vec::new(),
        "auto" => vec![
            format!("https://hf-mirror.com/{repo}"),
            format!("https://huggingface.co/{repo}"),
        ],
        "official" => vec![format!("https://huggingface.co/{repo}")],
        _ => {
            validate_url(source)?;
            vec![source.trim_end_matches('/').to_string()]
        }
    };
    let mut previous = 0;
    for info in files {
        let dst = dir.join(info.0);
        if check(&dst, info).is_err() {
            let file = tempfile::Builder::new()
                .prefix("download-")
                .suffix(".part")
                .tempfile_in(&dir)?
                .into_temp_path();
            let mut result = if let Some(base) = &local {
                let original = base.join(info.0);
                check(&original, info)
                    .with_context(|| format!("请确认同一文件夹内包含正确的 {}", info.0))?;
                fs::copy(original, &file)?;
                check(&file, info)
            } else {
                Err(anyhow::anyhow!("无可用下载地址"))
            };
            for src in &urls {
                ensure!(!CANCEL.load(Relaxed), "下载已取消");
                result = download(src, &file, info, previous);
                if result.is_ok() {
                    break;
                }
            }
            result.with_context(|| format!("{} 未通过下载校验", info.0))?;
            ensure!(!CANCEL.load(Relaxed), "下载已取消");
            file.persist(&dst)?;
        }
        previous += info.1;
        DONE.store(previous, Relaxed);
    }
    Ok(())
}
pub fn shutdown() {
    CANCEL.store(true, Relaxed);
    if let Ok(mut job) = JOB.lock() {
        if let Some((_, t)) = job.take() {
            let _ = t.join();
        }
    }
}
pub fn handle(hwnd: windows::Win32::Foundation::HWND, req: &Value) -> Result<Value> {
    let id = req["model"].as_str().unwrap_or("");
    let local = if req["action"] == "modelInstall" && req["source"] == "local" {
        Some(pick(hwnd, id)?)
    } else {
        None
    };
    let mut job = JOB.lock().unwrap();
    let mut status = json!({"models":true});
    if job.as_ref().is_some_and(|j| j.1.is_finished()) {
        let (name, task) = job.take().unwrap();
        match task.join().map_err(|_| anyhow::anyhow!("模型任务被中断"))? {
            Ok(()) => status["installed"] = json!(name),
            Err(e) => {
                status["error"] = json!(if CANCEL.load(Relaxed) {
                    "已取消下载".into()
                } else {
                    format!("{e:#}")
                })
            }
        }
    }
    match req["action"].as_str() {
        Some("modelInstall") => {
            ensure!(job.is_none(), "已有下载任务");
            spec(id)?;
            let name = id.to_string();
            let src = req["source"].as_str().unwrap_or("auto").to_owned();
            DONE.store(0, Relaxed);
            CANCEL.store(false, Relaxed);
            *job = Some((
                name.clone(),
                std::thread::spawn(move || install(&name, &src, local)),
            ));
        }
        Some("modelCancel") => CANCEL.store(true, Relaxed),
        Some("modelRemove") => {
            ensure!(job.is_none(), "请等待下载结束");
            let files = spec(id)?.1;
            let dir = root()?.join(id);
            safe(dir.parent().unwrap())?;
            safe(&dir)?;
            for info in files {
                let f = dir.join(info.0);
                if f.is_file() {
                    fs::remove_file(f)?;
                }
            }
            status["removed"] = json!(id);
        }
        _ => {}
    }
    if let Some((name, _)) = &*job {
        status["job"] = json!({"id":name,"bytes":DONE.load(Relaxed),"total":spec(name)?.1.iter().map(|s|s.1).sum::<u64>()});
    }
    for name in ["lite", "full"] {
        let (repo, files) = spec(name)?;
        let dir = root()?.join(name);
        let mut total = 0;
        let mut size = 0;
        let mut ready = true;
        for file in files {
            let len = fs::metadata(dir.join(file.0)).map(|m| m.len()).unwrap_or(0);
            total += file.1;
            size += len;
            ready &= file.1 == len;
        }
        status[name] = json!({"size":size,"ready":ready,"total":total,"repo":repo});
    }
    Ok(status)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_import_rejects_incomplete_files() {
        let dir = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        fs::write(src.path().join(LITE[0].0), b"invalid").unwrap();
        assert!(install_at(dir.path(), "lite", "local", Some(src.path().into())).is_err());
        assert!(!dir.path().join("lite").join(LITE[0].0).exists());
    }
    #[test]
    #[ignore = "requires the two downloaded reference models"]
    fn local_import() {
        let dir = tempfile::tempdir().unwrap();
        for id in ["lite", "full"] {
            let src = Path::new("build/checks/ui/ocr").join(id);
            install_at(dir.path(), id, "local", Some(src)).unwrap();
            for info in spec(id).unwrap().1 {
                check(&dir.path().join(id).join(info.0), info).unwrap();
            }
        }
    }
    #[test]
    fn integrity() {
        assert_eq!(
            digest(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(spec("../ui").is_err());
        assert!(validate_url("http://example.com").is_err());
        assert!(validate_url("https://example.org/my-model/").is_ok());
    }
}
