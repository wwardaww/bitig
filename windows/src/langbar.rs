//! Taskbar input-mode indicator (`GUID_LBI_INPUTMODE`): shows چ / ع / 𐱅 / Aa next to
//! the language switcher. Left click cycles modes, right click opens a mode menu.

use std::cell::RefCell;

use bitig_core::InputMode;
use windows::core::{implement, ComObject, Interface, Ref, Result, BSTR, GUID, HSTRING};
use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, FillRect, GdiFlush,
    GetStockObject, SelectObject, SetBkMode, SetTextColor, ANTIALIASED_QUALITY, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLACK_BRUSH, DIB_RGB_COLORS, DT_CENTER, DT_NOPREFIX, DT_SINGLELINE,
    DT_VCENTER, FW_NORMAL, FW_SEMIBOLD, HBITMAP, HBRUSH, TRANSPARENT,
};
use windows::Win32::System::Ole::{
    CONNECT_E_ADVISELIMIT, CONNECT_E_CANNOTCONNECT, CONNECT_E_NOCONNECTION,
};
use windows::Win32::UI::TextServices::{
    ITfLangBarItemButton, ITfLangBarItemButton_Impl, ITfLangBarItemSink, ITfLangBarItem_Impl,
    ITfMenu, ITfSource, ITfSource_Impl, TfLBIClick, GUID_LBI_INPUTMODE, TF_LANGBARITEMINFO,
    TF_LBI_CLK_LEFT, TF_LBI_ICON, TF_LBI_STYLE_BTN_BUTTON, TF_LBI_STYLE_SHOWNINTRAY, TF_LBI_TEXT,
    TF_LBI_TOOLTIP, TF_LBMENUF_CHECKED,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, DestroyMenu, GetSystemMetrics,
    TrackPopupMenuEx, HICON, ICONINFO, MF_CHECKED, MF_STRING, SM_CXSMICON, TPM_BOTTOMALIGN,
    TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
};

use crate::candidate_window::{draw_text, make_font_with_height};
use crate::globals::{mode_title, next_mode, system_uses_light_theme, CLSID_BITIG_TEXT_SERVICE};
use crate::text_service::TextService;

const SINK_COOKIE: u32 = 0x4249_5447; // 'BITG'
const MENU_BASE: u32 = 1;

const ALL_MODES: [InputMode; 4] = [
    InputMode::Latin,
    InputMode::Chagatai,
    InputMode::Ottoman,
    InputMode::Gokturk,
];

#[implement(ITfLangBarItemButton, ITfSource)]
pub struct LangBarButton {
    host: RefCell<Option<ComObject<TextService>>>,
    sink: RefCell<Option<ITfLangBarItemSink>>,
}

impl LangBarButton {
    pub fn new(host: ComObject<TextService>) -> Self {
        Self {
            host: RefCell::new(Some(host)),
            sink: RefCell::new(None),
        }
    }

    /// Breaks the reference cycle with the text service on deactivation.
    pub fn detach(&self) {
        self.host.borrow_mut().take();
        self.sink.borrow_mut().take();
    }

    /// Asks the language bar to re-query icon, text and tooltip.
    pub fn refresh(&self) {
        let sink = self.sink.borrow().clone();
        if let Some(sink) = sink {
            unsafe {
                let _ = sink.OnUpdate(TF_LBI_ICON | TF_LBI_TEXT | TF_LBI_TOOLTIP);
            }
        }
    }

    fn host(&self) -> Option<ComObject<TextService>> {
        self.host.borrow().clone()
    }

    fn mode(&self) -> InputMode {
        self.host()
            .map(|h| h.current_mode())
            .unwrap_or(InputMode::Latin)
    }

    fn request_mode(&self, mode: InputMode) {
        if let Some(host) = self.host() {
            TextService::apply_mode(&host, mode, None);
        }
    }
}

impl ITfLangBarItem_Impl for LangBarButton_Impl {
    fn GetInfo(&self, pinfo: *mut TF_LANGBARITEMINFO) -> Result<()> {
        if pinfo.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let mut info = TF_LANGBARITEMINFO {
            clsidService: CLSID_BITIG_TEXT_SERVICE,
            guidItem: GUID_LBI_INPUTMODE,
            dwStyle: TF_LBI_STYLE_BTN_BUTTON | TF_LBI_STYLE_SHOWNINTRAY,
            ulSort: 0,
            szDescription: [0; 32],
        };
        for (dst, src) in info
            .szDescription
            .iter_mut()
            .zip("Bitig yazım modu".encode_utf16().take(31))
        {
            *dst = src;
        }
        unsafe { pinfo.write(info) };
        Ok(())
    }

    fn GetStatus(&self) -> Result<u32> {
        Ok(0)
    }

    fn Show(&self, _fshow: windows::core::BOOL) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn GetTooltipString(&self) -> Result<BSTR> {
        Ok(BSTR::from(format!("Bitig — {}", mode_title(self.mode()))))
    }
}

impl ITfLangBarItemButton_Impl for LangBarButton_Impl {
    fn OnClick(&self, click: TfLBIClick, pt: &POINT, _prcarea: *const RECT) -> Result<()> {
        if click == TF_LBI_CLK_LEFT {
            self.request_mode(next_mode(self.mode()));
            return Ok(());
        }
        let Some(host) = self.host() else {
            return Ok(());
        };
        let owner = host.menu_owner_window().unwrap_or_default();
        let current = self.mode();
        unsafe {
            let menu = CreatePopupMenu()?;
            for (i, mode) in ALL_MODES.iter().enumerate() {
                let flags = if *mode == current {
                    MF_STRING | MF_CHECKED
                } else {
                    MF_STRING
                };
                let _ = AppendMenuW(
                    menu,
                    flags,
                    (MENU_BASE + i as u32) as usize,
                    &HSTRING::from(mode_title(*mode)),
                );
            }
            let cmd = TrackPopupMenuEx(
                menu,
                (TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN).0,
                pt.x,
                pt.y,
                owner,
                None,
            )
            .0 as u32;
            let _ = DestroyMenu(menu);
            if (MENU_BASE..MENU_BASE + 4).contains(&cmd) {
                self.request_mode(ALL_MODES[(cmd - MENU_BASE) as usize]);
            }
        }
        Ok(())
    }

    fn InitMenu(&self, pmenu: Ref<ITfMenu>) -> Result<()> {
        let menu = pmenu.ok()?;
        let current = self.mode();
        for (i, mode) in ALL_MODES.iter().enumerate() {
            let title: Vec<u16> = mode_title(*mode).encode_utf16().collect();
            let flags = if *mode == current {
                TF_LBMENUF_CHECKED
            } else {
                0
            };
            unsafe {
                menu.AddMenuItem(
                    MENU_BASE + i as u32,
                    flags,
                    HBITMAP::default(),
                    HBITMAP::default(),
                    &title,
                    std::ptr::null_mut(),
                )?;
            }
        }
        Ok(())
    }

    fn OnMenuSelect(&self, wid: u32) -> Result<()> {
        if (MENU_BASE..MENU_BASE + 4).contains(&wid) {
            self.request_mode(ALL_MODES[(wid - MENU_BASE) as usize]);
        }
        Ok(())
    }

    fn GetIcon(&self) -> Result<HICON> {
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
        let color = if system_uses_light_theme() {
            0x1B1B1B
        } else {
            0xFFFFFF
        };
        create_mode_icon(self.mode(), size, color)
    }

    fn GetText(&self) -> Result<BSTR> {
        Ok(BSTR::from(self.mode().symbol()))
    }
}

impl ITfSource_Impl for LangBarButton_Impl {
    fn AdviseSink(&self, riid: *const GUID, punk: Ref<windows::core::IUnknown>) -> Result<u32> {
        if riid.is_null() || unsafe { *riid } != ITfLangBarItemSink::IID {
            return Err(CONNECT_E_CANNOTCONNECT.into());
        }
        if self.sink.borrow().is_some() {
            return Err(CONNECT_E_ADVISELIMIT.into());
        }
        let sink: ITfLangBarItemSink = punk.ok()?.cast()?;
        *self.sink.borrow_mut() = Some(sink);
        Ok(SINK_COOKIE)
    }

    fn UnadviseSink(&self, dwcookie: u32) -> Result<()> {
        if dwcookie != SINK_COOKIE || self.sink.borrow_mut().take().is_none() {
            return Err(CONNECT_E_NOCONNECTION.into());
        }
        Ok(())
    }
}

/// Renders the mode symbol into an anti-aliased, transparent icon of `size` pixels.
/// `color` is `0xRRGGBB`. The caller (TSF) owns the returned icon.
pub fn create_mode_icon(mode: InputMode, size: i32, color: u32) -> Result<HICON> {
    let size = if size <= 0 { 16 } else { size };
    let bi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size, // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let color_bmp = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let dc = CreateCompatibleDC(None);
        let old_bmp = SelectObject(dc, color_bmp.into());
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        FillRect(dc, &rc, HBRUSH(GetStockObject(BLACK_BRUSH).0));

        let (face, height, weight) = match mode {
            InputMode::Latin => ("Segoe UI", size * 11 / 16, FW_SEMIBOLD.0 as i32),
            InputMode::Gokturk => ("Segoe UI Historic", size * 15 / 16, FW_NORMAL.0 as i32),
            _ => ("Segoe UI", size * 13 / 16, FW_NORMAL.0 as i32),
        };
        // Grayscale anti-aliasing so pixel coverage can be turned into alpha.
        let font = make_font_with_height(face, -height, weight, ANTIALIASED_QUALITY);
        let old_font = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, windows::Win32::Foundation::COLORREF(0x00FF_FFFF));
        draw_text(
            dc,
            mode.symbol(),
            &mut rc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        let _ = GdiFlush();
        SelectObject(dc, old_font);
        let _ = DeleteObject(font.into());
        SelectObject(dc, old_bmp);
        let _ = DeleteDC(dc);

        // White-on-black coverage -> straight-alpha glyph in `color`.
        let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
        for px in pixels.iter_mut() {
            let v = *px;
            let coverage = (v & 0xFF).max((v >> 8) & 0xFF).max((v >> 16) & 0xFF);
            *px = (coverage << 24) | (color & 0x00FF_FFFF);
        }

        let mask = CreateBitmap(size, size, 1, 1, None);
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color_bmp,
        };
        let icon = CreateIconIndirect(&info);
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color_bmp.into());
        icon
    }
}
