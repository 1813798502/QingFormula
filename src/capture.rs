//! A transient desktop overlay; only the rectangle the user confirms is read.
use anyhow::{ensure, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::cell::Cell;
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
thread_local! {
 static START:Cell<Option<POINT>>=const{Cell::new(None)};
 static END:Cell<Option<RECT>>=const{Cell::new(None)};
 static RUNNING:Cell<bool>=const{Cell::new(false)};
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmFlush() -> i32;
}
fn normalized(a: POINT, b: POINT) -> RECT {
    RECT {
        left: a.x.min(b.x),
        right: a.x.max(b.x),
        top: a.y.min(b.y),
        bottom: a.y.max(b.y),
    }
}
unsafe extern "system" fn overlay(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let mut p = POINT::default();
    match msg {
        WM_LBUTTONDOWN => {
            if GetCursorPos(&mut p).is_ok() {
                START.set(Some(p));
                let _ = SetCapture(hwnd);
            }
        }
        WM_MOUSEMOVE => {
            if START.get().is_some() {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut r = RECT::default();
            let _ = GetClientRect(hwnd, &mut r);
            FillRect(dc, &r, HBRUSH(GetStockObject(BLACK_BRUSH).0));
            if let Some(a) = START.get() {
                let _ = GetCursorPos(&mut p);
                let mut box_ = normalized(a, p);
                let mut origin = POINT::default();
                let _ = ClientToScreen(hwnd, &mut origin);
                let _ = OffsetRect(&mut box_, -origin.x, -origin.y);
                FillRect(dc, &box_, HBRUSH(GetStockObject(WHITE_BRUSH).0));
            } else {
                let _ = SetTextColor(dc, COLORREF(0xe8ffff));
                let _ = SetBkMode(dc, TRANSPARENT);
                let label: Vec<u16> = "拖动框选公式     Esc 或右键取消".encode_utf16().collect();
                let _ = TextOutW(
                    dc,
                    GetSystemMetrics(SM_CXSCREEN) / 2 - 110 - GetSystemMetrics(SM_XVIRTUALSCREEN),
                    40 - GetSystemMetrics(SM_YVIRTUALSCREEN),
                    &label,
                );
            }
            let _ = EndPaint(hwnd, &ps);
        }
        WM_LBUTTONUP => {
            if let Some(a) = START.take() {
                if GetCursorPos(&mut p).is_ok() {
                    END.set(Some(normalized(a, p)));
                }
                let _ = ReleaseCapture();
                let _ = DestroyWindow(hwnd);
            }
        }
        WM_KILLFOCUS => {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        WM_CLOSE | WM_RBUTTONDOWN | WM_CANCELMODE => {
            let _ = DestroyWindow(hwnd);
        }
        WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
            let _ = DestroyWindow(hwnd);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}
unsafe fn pixels(r: RECT, source: Option<HDC>) -> Result<String> {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    ensure!(
        w >= 6 && h >= 6 && i64::from(w) * i64::from(h) <= 6_000_000,
        "请框选清晰的单个公式"
    );
    let screen = GetDC(None);
    let dc = CreateCompatibleDC(Some(screen));
    let bm = CreateCompatibleBitmap(screen, w, h);
    let prev = SelectObject(dc, HGDIOBJ(bm.0));
    let copied = BitBlt(
        dc,
        0,
        0,
        w,
        h,
        source.or(Some(screen)),
        r.left,
        r.top,
        if source.is_some() {
            SRCCOPY
        } else {
            SRCCOPY | CAPTUREBLT
        },
    );
    let _ = SelectObject(dc, prev);
    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let mut data = vec![0u8; (w * h * 4) as usize];
    let rows = GetDIBits(
        dc,
        bm,
        0,
        h as u32,
        Some(data.as_mut_ptr().cast()),
        &mut info,
        DIB_RGB_COLORS,
    );
    let _ = DeleteObject(HGDIOBJ(bm.0));
    let _ = DeleteDC(dc);
    ReleaseDC(None, screen);
    copied?;
    ensure!(rows == h, "当前屏幕不支持截图，请改用粘贴");
    for px in data.chunks_exact_mut(4) {
        px.swap(0, 2);
        px[3] = 255;
    }
    let mut bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut bytes, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        enc.write_header()?.write_image_data(&data)?;
    }
    Ok(STANDARD.encode(bytes))
}
unsafe fn select() -> Result<Option<String>> {
    START.set(None);
    END.set(None);
    let instance = HINSTANCE(GetModuleHandleW(None)?.0);
    let class = WNDCLASSW {
        lpfnWndProc: Some(overlay),
        hInstance: instance,
        hCursor: LoadCursorW(None, IDC_CROSS)?,
        lpszClassName: w!("QingFormulaSelection"),
        ..Default::default()
    };
    let _ = RegisterClassW(&class);
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED,
        class.lpszClassName,
        PCWSTR::null(),
        WS_POPUP,
        GetSystemMetrics(SM_XVIRTUALSCREEN),
        GetSystemMetrics(SM_YVIRTUALSCREEN),
        GetSystemMetrics(SM_CXVIRTUALSCREEN),
        GetSystemMetrics(SM_CYVIRTUALSCREEN),
        None,
        None,
        Some(instance),
        None,
    )?;
    if let Err(e) =
        SetLayeredWindowAttributes(hwnd, COLORREF(0xffffff), 102, LWA_ALPHA | LWA_COLORKEY)
    {
        let _ = DestroyWindow(hwnd);
        return Err(e.into());
    }
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);
    let _ = SetFocus(Some(hwnd));
    #[cfg(feature = "checks")]
    PostMessageW(
        Some(hwnd),
        WM_KEYDOWN,
        WPARAM(VK_ESCAPE.0 as usize),
        LPARAM(0),
    )?;
    let mut event = MSG::default();
    while IsWindow(Some(hwnd)).as_bool() {
        let rc = GetMessageW(&mut event, None, 0, 0).0;
        if rc <= 0 {
            PostQuitMessage(0);
            break;
        }
        let _ = TranslateMessage(&event);
        DispatchMessageW(&event);
    }
    DwmFlush();
    END.take().map(|r| pixels(r, None)).transpose()
}
pub fn start(main: HWND) -> Result<Option<String>> {
    if RUNNING.replace(true) {
        return Ok(None);
    }
    unsafe {
        let minimized = IsIconic(main).as_bool();
        let _ = ShowWindow(main, SW_HIDE);
        DwmFlush();
        let res = select();
        let _ = ShowWindow(
            main,
            if minimized && matches!(res, Ok(None)) {
                SW_SHOWMINNOACTIVE
            } else if minimized {
                SW_RESTORE
            } else {
                SW_SHOW
            },
        );
        let _ = SetForegroundWindow(main);
        RUNNING.set(false);
        res
    }
}
#[test]
fn drag_backwards() {
    let r = normalized(POINT { x: 15, y: 20 }, POINT { x: -8, y: 1 });
    assert_eq!((r.left, r.top, r.right, r.bottom), (-8, 1, 15, 20));
}
#[cfg(feature = "checks")]
pub fn verify(main: HWND) -> Result<()> {
    unsafe {
        ensure!(start(main)?.is_none(), "Esc did not cancel");
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bm = CreateCompatibleBitmap(screen, 64, 48);
        let old = SelectObject(dc, HGDIOBJ(bm.0));
        let _ = PatBlt(dc, 0, 0, 64, 48, WHITENESS);
        let _ = PatBlt(dc, 15, 12, 10, 6, BLACKNESS);
        let encoded = pixels(
            RECT {
                left: 10,
                top: 10,
                right: 50,
                bottom: 30,
            },
            Some(dc),
        );
        let _ = SelectObject(dc, old);
        let _ = DeleteObject(HGDIOBJ(bm.0));
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        let bytes = STANDARD.decode(encoded?)?;
        let mut reader = png::Decoder::new(bytes.as_slice()).read_info()?;
        let mut data = vec![0; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut data)?;
        ensure!(
            (frame.width, frame.height) == (40, 20)
                && data[0] == 255
                && data[(2 * 40 + 5) * 4] == 0,
            "unexpected crop or PNG"
        );
        println!("PASS snip overlay Esc, generated GDI image, crop and PNG");
    }
    Ok(())
}
