//! Non-activating Win32 popup that lists candidates below the composition.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Once;

use bitig_core::{Candidate, InputMode};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontIndirectW,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, FrameRect, GetDC,
    GetMonitorInfoW, GetStockObject, InvalidateRect, MonitorFromRect, ReleaseDC, RoundRect,
    SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY, DEFAULT_CHARSET, DRAW_TEXT_FORMAT,
    DT_CALCRECT, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER,
    FONT_QUALITY, FW_NORMAL, FW_SEMIBOLD, HDC, HFONT, HGDIOBJ, LOGFONTW, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, NULL_PEN, PAINTSTRUCT, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetWindowLongPtrW, IsWindow,
    IsWindowVisible, LoadCursorW, RegisterClassExW, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    CREATESTRUCTW, CS_DROPSHADOW, CS_HREDRAW, CS_IME, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST,
    IDC_ARROW, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_SHOWWINDOW, SW_HIDE,
    WM_DPICHANGED, WM_ERASEBKGND, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_NCCREATE, WM_NCDESTROY,
    WM_PAINT, WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::globals::{apps_use_light_theme, dll_instance};

const CLASS_NAME: PCWSTR = w!("BitigCandidateWindow");
static REGISTER_CLASS: Once = Once::new();

struct Palette {
    background: COLORREF,
    border: COLORREF,
    text: COLORREF,
    secondary: COLORREF,
    selected_background: COLORREF,
    selected_text: COLORREF,
    selected_secondary: COLORREF,
}

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

fn palette() -> Palette {
    if apps_use_light_theme() {
        Palette {
            background: rgb(0xFF, 0xFF, 0xFF),
            border: rgb(0xC8, 0xC8, 0xC8),
            text: rgb(0x1B, 0x1B, 0x1B),
            secondary: rgb(0x6B, 0x6B, 0x6B),
            selected_background: rgb(0x00, 0x5F, 0xB8),
            selected_text: rgb(0xFF, 0xFF, 0xFF),
            selected_secondary: rgb(0xDC, 0xE9, 0xF7),
        }
    } else {
        Palette {
            background: rgb(0x2B, 0x2B, 0x2B),
            border: rgb(0x45, 0x45, 0x45),
            text: rgb(0xF2, 0xF2, 0xF2),
            secondary: rgb(0xA8, 0xA8, 0xA8),
            selected_background: rgb(0x4C, 0xC2, 0xFF),
            selected_text: rgb(0x00, 0x1A, 0x2E),
            selected_secondary: rgb(0x12, 0x3A, 0x55),
        }
    }
}

pub(crate) fn make_font(face: &str, point_size: i32, dpi: u32, weight: i32) -> HFONT {
    make_font_with_height(
        face,
        -(point_size * dpi as i32 / 72),
        weight,
        CLEARTYPE_QUALITY,
    )
}

pub(crate) fn make_font_with_height(
    face: &str,
    height: i32,
    weight: i32,
    quality: FONT_QUALITY,
) -> HFONT {
    let mut lf = LOGFONTW {
        lfHeight: height,
        lfWeight: weight,
        lfCharSet: DEFAULT_CHARSET,
        lfQuality: quality,
        ..Default::default()
    };
    for (dst, src) in lf.lfFaceName.iter_mut().zip(face.encode_utf16().take(31)) {
        *dst = src;
    }
    unsafe { CreateFontIndirectW(&lf) }
}

pub(crate) fn draw_text(hdc: HDC, text: &str, rect: &mut RECT, format: DRAW_TEXT_FORMAT) {
    let mut buf: Vec<u16> = text.encode_utf16().collect();
    if buf.is_empty() {
        return;
    }
    unsafe { DrawTextW(hdc, &mut buf, rect, format) };
}

fn measure(hdc: HDC, font: HFONT, text: &str) -> (i32, i32) {
    if text.is_empty() {
        return (0, 0);
    }
    unsafe {
        let old = SelectObject(hdc, font.into());
        let mut rc = RECT::default();
        draw_text(
            hdc,
            text,
            &mut rc,
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
        (rc.right - rc.left, rc.bottom - rc.top)
    }
}

fn secondary_text(c: &Candidate) -> String {
    match (c.label.is_empty(), c.note.is_empty()) {
        (false, false) => format!("{} · {}", c.label, c.note),
        (false, true) => c.label.clone(),
        (true, false) => c.note.clone(),
        (true, true) => String::new(),
    }
}

#[derive(Default)]
struct Fonts {
    dpi: u32,
    mode: Option<InputMode>,
    script: HFONT,
    ui: HFONT,
    number: HFONT,
}

impl Fonts {
    fn release(&mut self) {
        for f in [self.script, self.ui, self.number] {
            if !f.is_invalid() {
                unsafe {
                    let _ = DeleteObject(f.into());
                }
            }
        }
        *self = Fonts::default();
    }
}

#[derive(Default, Clone, Copy)]
struct Metrics {
    width: i32,
    height: i32,
    row_height: i32,
    number_width: i32,
    text_width: i32,
}

pub type ClickHandler = Rc<dyn Fn(usize)>;

/// Candidate popup. All state uses interior mutability so the window
/// procedure can safely re-enter while the owner calls Win32 APIs.
#[derive(Default)]
pub struct CandidateWindow {
    hwnd: Cell<HWND>,
    candidates: RefCell<Vec<Candidate>>,
    selected: Cell<usize>,
    mode: Cell<Option<InputMode>>,
    anchor: Cell<RECT>,
    fonts: RefCell<Fonts>,
    metrics: Cell<Metrics>,
    on_click: RefCell<Option<ClickHandler>>,
}

impl CandidateWindow {
    pub fn set_click_handler(&self, handler: Option<ClickHandler>) {
        *self.on_click.borrow_mut() = handler;
    }

    fn register_class() {
        REGISTER_CLASS.call_once(|| unsafe {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW | CS_IME,
                lpfnWndProc: Some(wnd_proc),
                hInstance: dll_instance(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: CLASS_NAME,
                ..Default::default()
            };
            RegisterClassExW(&wc);
        });
    }

    fn ensure_window(&self) -> Option<HWND> {
        let hwnd = self.hwnd.get();
        if !hwnd.is_invalid() && unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            return Some(hwnd);
        }
        Self::register_class();
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS_NAME,
                w!(""),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(dll_instance()),
                Some(self as *const Self as *const _),
            )
        }
        .ok()?;
        self.hwnd.set(hwnd);
        // Windows 11: small rounded corners like the system IME candidate list.
        let round_small: i32 = 3; // DWMWCP_ROUNDSMALL
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWINDOWATTRIBUTE(33), // DWMWA_WINDOW_CORNER_PREFERENCE
                &round_small as *const i32 as *const _,
                std::mem::size_of::<i32>() as u32,
            );
        }
        Some(hwnd)
    }

    /// Window handle (created on demand), e.g. as owner for popup menus.
    pub fn handle(&self) -> Option<HWND> {
        self.ensure_window()
    }

    pub fn destroy(&self) {
        let hwnd = self.hwnd.get();
        if !hwnd.is_invalid() {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
        self.hwnd.set(HWND::default());
        self.fonts.borrow_mut().release();
    }

    pub fn is_visible(&self) -> bool {
        let hwnd = self.hwnd.get();
        !hwnd.is_invalid() && unsafe { IsWindowVisible(hwnd) }.as_bool()
    }

    fn scale(&self, px: i32) -> i32 {
        let dpi = self.fonts.borrow().dpi;
        px * if dpi == 0 { 96 } else { dpi as i32 } / 96
    }

    fn ensure_fonts(&self) {
        let hwnd = self.hwnd.get();
        let mut dpi = unsafe {
            if hwnd.is_invalid() {
                GetDpiForSystem()
            } else {
                GetDpiForWindow(hwnd)
            }
        };
        if dpi == 0 {
            dpi = 96;
        }
        let mode = self.mode.get();
        let mut fonts = self.fonts.borrow_mut();
        if !fonts.script.is_invalid() && fonts.dpi == dpi && fonts.mode == mode {
            return;
        }
        fonts.release();
        let script_face = if mode == Some(InputMode::Gokturk) {
            "Segoe UI Historic"
        } else {
            "Segoe UI"
        };
        fonts.dpi = dpi;
        fonts.mode = mode;
        fonts.script = make_font(script_face, 16, dpi, FW_NORMAL.0 as i32);
        fonts.ui = make_font("Segoe UI", 10, dpi, FW_NORMAL.0 as i32);
        fonts.number = make_font("Segoe UI", 9, dpi, FW_SEMIBOLD.0 as i32);
    }

    fn layout(&self) {
        self.ensure_fonts();
        let hwnd = self.hwnd.get();
        let (script, ui, number) = {
            let f = self.fonts.borrow();
            (f.script, f.ui, f.number)
        };
        let hdc = unsafe { GetDC(Some(hwnd)) };
        let number_width = measure(hdc, number, "9").0;
        let mut text_width = 0;
        let mut secondary_width = 0;
        let mut line_height = measure(hdc, script, "Agچ").1.max(measure(hdc, ui, "Ag").1);
        for c in self.candidates.borrow().iter() {
            let (tw, th) = measure(hdc, script, &c.text);
            let (sw, _) = measure(hdc, ui, &secondary_text(c));
            text_width = text_width.max(tw);
            secondary_width = secondary_width.max(sw);
            line_height = line_height.max(th);
        }
        unsafe { ReleaseDC(Some(hwnd), hdc) };

        let count = self.candidates.borrow().len() as i32;
        let text_width = text_width.max(self.scale(24));
        let row_height = line_height + self.scale(6);
        let secondary = if secondary_width > 0 {
            self.scale(14) + secondary_width
        } else {
            0
        };
        self.metrics.set(Metrics {
            width: self.scale(4) * 2
                + self.scale(10)
                + number_width
                + self.scale(10)
                + text_width
                + secondary
                + self.scale(14),
            height: self.scale(4) * 2 + row_height * count,
            row_height,
            number_width,
            text_width,
        });
    }

    /// Replaces the candidate list. Hides the window when the list is empty.
    pub fn set_candidates(&self, candidates: Vec<Candidate>, selected: usize, mode: InputMode) {
        let empty = candidates.is_empty();
        *self.candidates.borrow_mut() = candidates;
        self.selected.set(selected);
        self.mode.set(Some(mode));
        if empty {
            self.hide();
            return;
        }
        if self.ensure_window().is_some() {
            self.layout();
        }
    }

    pub fn set_selected(&self, selected: usize) {
        self.selected.set(selected);
        let hwnd = self.hwnd.get();
        if !hwnd.is_invalid() {
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
    }

    /// Shows the list below `anchor` (screen coordinates of the composition).
    pub fn show(&self, anchor: RECT) {
        self.anchor.set(anchor);
        if self.candidates.borrow().is_empty() {
            return;
        }
        let Some(hwnd) = self.ensure_window() else {
            return;
        };
        if self.fonts.borrow().dpi != unsafe { GetDpiForWindow(hwnd) } {
            self.layout();
        }
        let m = self.metrics.get();
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        unsafe {
            let monitor = MonitorFromRect(&anchor, MONITOR_DEFAULTTONEAREST);
            let _ = GetMonitorInfoW(monitor, &mut mi);
        }
        let work = mi.rcWork;
        let gap = self.scale(3);
        let mut x = anchor.left;
        let mut y = anchor.bottom + gap;
        if y + m.height > work.bottom {
            y = anchor.top - gap - m.height;
        }
        y = y.max(work.top);
        if x + m.width > work.right {
            x = work.right - m.width;
        }
        x = x.max(work.left);
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                m.width,
                m.height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER,
            );
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }

    pub fn hide(&self) {
        if self.is_visible() {
            unsafe {
                let _ = ShowWindow(self.hwnd.get(), SW_HIDE);
            }
        }
    }

    fn hit_test(&self, y: i32) -> Option<usize> {
        let m = self.metrics.get();
        let top = self.scale(4);
        if y < top || m.row_height <= 0 {
            return None;
        }
        let index = ((y - top) / m.row_height) as usize;
        (index < self.candidates.borrow().len()).then_some(index)
    }

    fn paint(&self, target: HDC) {
        let hwnd = self.hwnd.get();
        let mut client = RECT::default();
        unsafe {
            let _ = GetClientRect(hwnd, &mut client);
        }
        let (w, h) = (client.right, client.bottom);
        let m = self.metrics.get();
        let (script, ui, number) = {
            let f = self.fonts.borrow();
            (f.script, f.ui, f.number)
        };
        let p = palette();
        let rtl = self.mode.get() != Some(InputMode::Latin);
        let selected = self.selected.get();

        unsafe {
            let hdc = CreateCompatibleDC(Some(target));
            let bmp = CreateCompatibleBitmap(target, w, h);
            let old_bmp = SelectObject(hdc, bmp.into());

            let bg = CreateSolidBrush(p.background);
            FillRect(hdc, &client, bg);
            let _ = DeleteObject(bg.into());
            let border = CreateSolidBrush(p.border);
            FrameRect(hdc, &client, border);
            let _ = DeleteObject(border.into());
            SetBkMode(hdc, TRANSPARENT);

            let top = self.scale(4);
            for (i, c) in self.candidates.borrow().iter().enumerate() {
                let row = RECT {
                    left: self.scale(4),
                    top: top + i as i32 * m.row_height,
                    right: w - self.scale(4),
                    bottom: top + (i as i32 + 1) * m.row_height,
                };
                let is_selected = i == selected;
                if is_selected {
                    let brush = CreateSolidBrush(p.selected_background);
                    let old_brush = SelectObject(hdc, brush.into());
                    let old_pen = SelectObject(hdc, GetStockObject(NULL_PEN));
                    let radius = self.scale(6);
                    let _ = RoundRect(
                        hdc,
                        row.left,
                        row.top,
                        row.right + 1,
                        row.bottom + 1,
                        radius,
                        radius,
                    );
                    SelectObject(hdc, old_pen);
                    SelectObject(hdc, old_brush);
                    let _ = DeleteObject(brush.into());
                }

                let mut x = row.left + self.scale(10);
                let mut num_rc = RECT {
                    left: x,
                    top: row.top,
                    right: x + m.number_width,
                    bottom: row.bottom,
                };
                SelectObject(hdc, HGDIOBJ::from(number));
                SetTextColor(
                    hdc,
                    if is_selected {
                        p.selected_secondary
                    } else {
                        p.secondary
                    },
                );
                draw_text(
                    hdc,
                    &(i + 1).to_string(),
                    &mut num_rc,
                    DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                );
                x += m.number_width + self.scale(10);

                let mut text_rc = RECT {
                    left: x,
                    top: row.top,
                    right: x + m.text_width,
                    bottom: row.bottom,
                };
                SelectObject(hdc, HGDIOBJ::from(script));
                SetTextColor(hdc, if is_selected { p.selected_text } else { p.text });
                draw_text(
                    hdc,
                    &c.text,
                    &mut text_rc,
                    DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | if rtl { DT_RIGHT } else { DT_LEFT },
                );
                x += m.text_width + self.scale(14);

                let secondary = secondary_text(c);
                if !secondary.is_empty() {
                    let mut sec_rc = RECT {
                        left: x,
                        top: row.top,
                        right: row.right - self.scale(10),
                        bottom: row.bottom,
                    };
                    SelectObject(hdc, HGDIOBJ::from(ui));
                    SetTextColor(
                        hdc,
                        if is_selected {
                            p.selected_secondary
                        } else {
                            p.secondary
                        },
                    );
                    draw_text(
                        hdc,
                        &secondary,
                        &mut sec_rc,
                        DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
                    );
                }
            }

            let _ = BitBlt(target, 0, 0, w, h, Some(hdc), 0, 0, SRCCOPY);
            SelectObject(hdc, old_bmp);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(hdc);
        }
    }

    fn handle_message(&self, hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                unsafe {
                    let hdc = BeginPaint(hwnd, &mut ps);
                    self.paint(hdc);
                    let _ = EndPaint(hwnd, &ps);
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                self.layout();
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                if let Some(index) = self.hit_test(y) {
                    let handler = self.on_click.borrow().clone();
                    if let Some(handler) = handler {
                        handler(index);
                    }
                }
                LRESULT(0)
            }
            WM_NCDESTROY => {
                unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
                self.hwnd.set(HWND::default());
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }
}

impl Drop for CandidateWindow {
    fn drop(&mut self) {
        self.destroy();
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lparam.0 as *const CREATESTRUCTW;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as _);
    }
    let this = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const CandidateWindow;
    // `hwnd` is only stored after CreateWindowExW returns; until then use defaults.
    if let Some(window) = this.as_ref() {
        if window.hwnd.get() == hwnd {
            return window.handle_message(hwnd, msg, wparam, lparam);
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
