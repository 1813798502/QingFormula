use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::mpsc,
};
use webview2_com::{
    CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, Microsoft::Web::WebView2::Win32::*,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    PermissionRequestedEventHandler, WebMessageReceivedEventHandler,
};
use windows::{
    core::{w, Interface, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
const HOME: &str = "https://qing.local/index.html";
const REQUEST: u32 = WM_APP + 11;
const RIBBON: u32 = WM_APP + 12;
const COMMANDS: [&str; 8] = [
    "open",
    "read",
    "capture",
    "mini",
    "number",
    "reference",
    "style",
    "batch",
];
const HOSTS: [&str; 2] = ["word", "wps"];

fn ribbon_args(args: &[String]) -> Result<(usize, usize)> {
    ensure!(args.len() == 3 && args[0] == "--ribbon", "功能区参数无效");
    let host = HOSTS
        .iter()
        .position(|&v| v == args[1])
        .context("未知办公软件")?;
    let action = COMMANDS
        .iter()
        .position(|&v| v == args[2])
        .context("未知功能区命令")?;
    Ok((host, action))
}

#[test]
fn ribbon_commands() {
    let args = |s: &str| ribbon_args(&s.split_whitespace().map(str::to_owned).collect::<Vec<_>>());
    assert_eq!(args("--ribbon word open").unwrap(), (0, 0));
    assert_eq!(args("--ribbon wps batch").unwrap(), (1, 7));
    for s in [
        "--ribbon wps insert",
        "--ribbon word read more",
        "--ribbon excel open",
        "--ribbon",
    ] {
        assert!(args(s).is_err());
    }
}
thread_local! {
    static PENDING:Cell<Option<(usize,usize)>>=const{Cell::new(None)};
    static CONTROL:RefCell<Option<ICoreWebView2Controller>>=const{RefCell::new(None)};
    static MESSAGES:RefCell<VecDeque<String>>=const{RefCell::new(VecDeque::new())};
    static SHORTCUT:Cell<bool>=const{Cell::new(false)};
    static NORMAL:Cell<Option<WINDOWPLACEMENT>>=const{Cell::new(None)};
    static SNIP:Cell<bool>=const{Cell::new(false)};
}

pub fn mini(hwnd: HWND, enabled: bool, pinned: bool) -> Result<Value> {
    unsafe {
        if enabled && NORMAL.get().is_none() {
            let mut old = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            GetWindowPlacement(hwnd, &mut old)?;
            if IsZoomed(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let mut r = RECT::default();
            GetWindowRect(hwnd, &mut r)?;
            let dpi = GetDpiForWindow(hwnd).max(96) as i32;
            let w = 535 * dpi / 96;
            let h = 322 * dpi / 96;
            NORMAL.set(Some(old));
            if let Err(e) = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                r.right - w,
                r.top,
                w,
                h,
                SWP_NOACTIVATE,
            ) {
                NORMAL.set(None);
                return Err(e.into());
            }
        } else if !enabled {
            if let Some(saved) = NORMAL.take() {
                SetWindowPlacement(hwnd, &saved)?;
                SetWindowPos(
                    hwnd,
                    Some(if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST }),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
                )?;
            }
        }
        Ok(json!({"mini":NORMAL.get().is_some()}))
    }
}
fn controller() -> Option<ICoreWebView2Controller> {
    CONTROL.with(|c| c.borrow().clone())
}

unsafe extern "system" fn window(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_GETMINMAXINFO => {
            let dpi = GetDpiForWindow(hwnd).max(96) as i32;
            let info = &mut *(lp.0 as *mut MINMAXINFO);
            let (mw, mh) = if NORMAL.get().is_some() {
                (460, 280)
            } else {
                (710, 575)
            };
            info.ptMinTrackSize = POINT {
                x: (mw * dpi / 96).min(GetSystemMetrics(SM_CXSCREEN)),
                y: (mh * dpi / 96).min(GetSystemMetrics(SM_CYSCREEN)),
            };
        }
        WM_SIZE => {
            if let Some(c) = controller() {
                let mut r = RECT::default();
                if GetClientRect(hwnd, &mut r).is_ok() {
                    let _ = c.SetBounds(r);
                }
            }
        }
        WM_MOVE => {
            if let Some(c) = controller() {
                let _ = c.NotifyParentWindowPositionChanged();
            }
        }
        WM_SETFOCUS => {
            if let Some(c) = controller() {
                let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            }
        }
        RIBBON => {
            if wp.0 < HOSTS.len() && (lp.0 as usize) < COMMANDS.len() {
                PENDING.set(Some((wp.0, lp.0 as usize)));
                if let Some(c) = controller() {
                    if let Ok(view) = c.CoreWebView2() {
                        let _ = view.PostWebMessageAsJson(w!("{\"ribbonWake\":true}"));
                    }
                }
            }
        }
        WM_HOTKEY if wp.0 == 754 => {
            if let Some(c) = controller() {
                if let Ok(view) = c.CoreWebView2() {
                    let _ = view.PostWebMessageAsJson(w!("{\"snip\":true}"));
                }
            }
        }
        WM_HOTKEY if wp.0 == 753 => {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
        }
        REQUEST => {
            let raw = MESSAGES.with(|m| m.borrow_mut().pop_front());
            if let (Some(data), Some(c)) = (raw, controller()) {
                let hotkey = SHORTCUT.with(Cell::get);
                let reply = process(hwnd, &data, hotkey)
                    .unwrap_or_else(|e| json!({"ok":false,"hotkey":hotkey,"msg":format!("{e:#}")}));
                if !reply.is_null() {
                    if let Ok(view) = c.CoreWebView2() {
                        let _ = view.PostWebMessageAsJson(&HSTRING::from(reply.to_string()));
                    }
                }
            }
        }
        WM_DESTROY => {
            crate::models::shutdown();
            crate::office::forget();
            if SNIP.get() {
                let _ = UnregisterHotKey(Some(hwnd), 754);
            }
            if SHORTCUT.with(Cell::get) {
                let _ = UnregisterHotKey(Some(hwnd), 753);
            }
            let old = CONTROL.with(|c| c.borrow_mut().take());
            if let Some(c) = old {
                let _ = c.Close();
            }
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}

fn process(hwnd: HWND, raw: &str, hotkey: bool) -> Result<Value> {
    ensure!(raw.len() < 36_000_000, "请求过大");
    let req: Value = serde_json::from_str(raw)?;
    #[cfg(feature = "checks")]
    if req["action"] == "log" {
        println!("CHECK {}", req["text"].as_str().unwrap_or(""));
        return Ok(Value::Null);
    }
    #[cfg(feature = "checks")]
    if req["action"] == "verify" {
        let outcome = (|| -> Result<()> {
            let mut r = RECT::default();
            let mut small = RECT::default();
            let mut restored = RECT::default();
            unsafe {
                GetWindowRect(hwnd, &mut r)?;
            }
            mini(hwnd, true, false)?;
            unsafe {
                GetWindowRect(hwnd, &mut small)?;
            }
            mini(hwnd, false, false)?;
            unsafe {
                GetWindowRect(hwnd, &mut restored)?;
            }
            ensure!(
                small.right - small.left < r.right - r.left && restored == r,
                "mini window sizing"
            );
            println!("PASS mini window geometry restored");
            crate::capture::verify(hwnd)?;
            crate::checks::run(&req)
        })();
        if let Err(ref e) = outcome {
            eprintln!("FAILED {e:#}");
            std::process::exit(1);
        }
        unsafe {
            PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))?;
        }
        return Ok(Value::Null);
    }
    let mut reply = crate::handle(hwnd, &req, hotkey)?;
    if reply["targets"] == true {
        reply["snipKey"] = json!(SNIP.get());
        if let Some((host, action)) = PENDING.take() {
            reply["host"] = json!(HOSTS[host]);
            reply["ribbon"] = json!(COMMANDS[action]);
        }
    }
    Ok(reply)
}

fn create_controller(
    hwnd: HWND,
    runtime: Option<PathBuf>,
    profile: PathBuf,
) -> Result<ICoreWebView2Controller> {
    let (tx, rx) = mpsc::channel();
    let profile = HSTRING::from(profile.as_os_str());
    let folder = runtime
        .map(|p| HSTRING::from(p.as_os_str()))
        .unwrap_or_default();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            let exe = if folder.is_empty() {
                PCWSTR::null()
            } else {
                PCWSTR(folder.as_ptr())
            };
            CreateCoreWebView2EnvironmentWithOptions(exe, &profile, None, &handler)
                .map_err(Into::into)
        }),
        Box::new(move |hr, env| {
            hr?;
            let _ = tx.send(env);
            Ok(())
        }),
    )?;
    let env = rx.recv()?.context("WebView2 环境创建失败")?;
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            env.CreateCoreWebView2Controller(hwnd, &handler)
                .map_err(Into::into)
        }),
        Box::new(move |hr, controller| {
            hr?;
            let _ = tx.send(controller);
            Ok(())
        }),
    )?;
    rx.recv()?.context("WebView2 控件创建失败")
}

unsafe fn configure(hwnd: HWND, c: &ICoreWebView2Controller, base: &Path) -> Result<()> {
    let mut r = RECT::default();
    GetClientRect(hwnd, &mut r)?;
    c.SetBounds(r)?;
    c.SetIsVisible(true)?;
    let web = c.CoreWebView2()?;
    let settings = web.Settings()?;
    settings.SetAreDevToolsEnabled(false)?;
    settings.SetAreDefaultContextMenusEnabled(false)?;
    settings.SetIsStatusBarEnabled(false)?;
    settings.SetIsZoomControlEnabled(false)?;
    let ui = base.join("ui");
    ensure!(ui.join("index.html").is_file(), "缺少 ui/index.html");
    web.cast::<ICoreWebView2_3>()?
        .SetVirtualHostNameToFolderMapping(
            w!("qing.local"),
            &HSTRING::from(ui.as_os_str()),
            COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_DENY,
        )?;
    let mut token = 0;
    web.add_NavigationStarting(
        &NavigationStartingEventHandler::create(Box::new(|_, args| {
            if let Some(a) = args {
                let mut url = PWSTR::null();
                a.Uri(&mut url)?;
                a.SetCancel(CoTaskMemPWSTR::from(url).to_string() != HOME)?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_NewWindowRequested(
        &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
            if let Some(a) = args {
                a.SetHandled(true)?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.add_PermissionRequested(
        &PermissionRequestedEventHandler::create(Box::new(|_, args| {
            if let Some(a) = args {
                a.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    // Dispatch after the WebView callback returns, so modal file dialogs are safe.
    web.add_WebMessageReceived(
        &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            if let Some(a) = args {
                let mut url = PWSTR::null();
                a.Source(&mut url)?;
                if CoTaskMemPWSTR::from(url).to_string() != HOME {
                    return Ok(());
                }
                let mut data = PWSTR::null();
                a.WebMessageAsJson(&mut data)?;
                let raw = CoTaskMemPWSTR::from(data).to_string();
                MESSAGES.with(|q| q.borrow_mut().push_back(raw));
                PostMessageW(Some(hwnd), REQUEST, WPARAM(0), LPARAM(0))?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    web.Navigate(&HSTRING::from(HOME))?;
    Ok(())
}

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

pub fn run() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|s| s == "--ribbon") {
        PENDING.set(Some(ribbon_args(&args)?));
    }
    #[cfg(not(feature = "checks"))]
    if PENDING.get().is_some() || args.first().is_some_and(|s| s == "--activate") {
        unsafe {
            if let Ok(active) = FindWindowW(w!("QingFormulaRust"), w!("轻公式 3.3  ·  Rust")) {
                if IsIconic(active).as_bool() {
                    let _ = ShowWindow(active, SW_RESTORE);
                }
                let _ = SetForegroundWindow(active);
                if let Some((host, action)) = PENDING.take() {
                    PostMessageW(Some(active), RIBBON, WPARAM(host), LPARAM(action as isize))?;
                }
                return Ok(());
            }
        }
    }
    let base = std::env::current_exe()?
        .parent()
        .context("缺少程序目录")?
        .to_owned();
    #[cfg(not(feature = "checks"))]
    let profile = PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA 不可用")?)
        .join("QingFormulaRust");
    #[cfg(feature = "checks")]
    let profile = base.join("test-profile");
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _apartment = Apartment;
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: LoadIconW(Some(instance), PCWSTR(1usize as *const u16)).unwrap_or_default(),
            lpszClassName: w!("QingFormulaRust"),
            ..Default::default()
        };
        ensure!(RegisterClassW(&class) != 0, "无法注册窗口");
        let scale = GetDpiForSystem() as i32;
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let (width, height) = ((945 * scale / 96).min(sw), (750 * scale / 96).min(sh - 54));
        let hwnd = CreateWindowExW(
            Default::default(),
            class.lpszClassName,
            w!("轻公式 3.3  ·  Rust"),
            WS_OVERLAPPEDWINDOW,
            (sw - width) / 2,
            ((sh - height) / 2 - 20).max(0),
            width,
            height,
            None,
            None,
            Some(instance),
            None,
        )?;
        let runtime = base.join("WebView2");
        let c = if runtime.join("msedgewebview2.exe").is_file() {
            create_controller(hwnd, Some(runtime), profile.clone())
                .or_else(|_| create_controller(hwnd, None, profile.with_extension("system")))?
        } else {
            create_controller(hwnd, None, profile)?
        };
        CONTROL.with(|s| *s.borrow_mut() = Some(c.clone()));
        if !cfg!(feature = "checks") {
            SNIP.set(
                RegisterHotKey(
                    Some(hwnd),
                    754,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                    b'S' as u32,
                )
                .is_ok(),
            );
            SHORTCUT.with(|s| {
                s.set(
                    RegisterHotKey(
                        Some(hwnd),
                        753,
                        MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                        b'Q' as u32,
                    )
                    .is_ok(),
                )
            });
        }
        configure(hwnd, &c, &base)?;
        let _ = ShowWindow(hwnd, SW_SHOW);
        let mut msg = MSG::default();
        loop {
            let code = GetMessageW(&mut msg, None, 0, 0).0;
            if code == 0 {
                break;
            }
            ensure!(code != -1, "窗口消息读取失败");
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}
