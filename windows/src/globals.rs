//! Shared identifiers and small Win32 helpers.

use std::sync::atomic::{AtomicIsize, Ordering};

use bitig_core::InputMode;
use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::System::Registry::{
    RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD,
};

/// COM class id of the Bitig text service.
pub const CLSID_BITIG_TEXT_SERVICE: GUID = GUID::from_u128(0x71eb0109_1e9e_4985_ac4a_b3a4c7330882);
/// Language profile id of `Türkçe (Bitig)`.
pub const GUID_BITIG_PROFILE: GUID = GUID::from_u128(0xf02b8115_8260_4005_91f4_46d61a202a89);
/// Display attribute (dotted underline) applied to the Latin preedit.
pub const GUID_BITIG_DISPLAY_ATTRIBUTE_INPUT: GUID =
    GUID::from_u128(0xffa579a2_dc97_4252_8e1a_ebeba913306d);

/// `MAKELANGID(LANG_TURKISH, SUBLANG_TURKISH_TURKEY)`.
pub const TURKISH_LANGID: u16 = 0x041F;
pub const PROFILE_DESCRIPTION: &str = "Türkçe (Bitig)";
pub const SERVICE_DESCRIPTION: &str = "Bitig Turkic IME";
pub const ICON_FILE_NAME: &str = "bitig.ico";

const SETTINGS_KEY: &str = "Software\\Bitig";
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

/// Old Turkic separator `⁚` (U+205A) inserted by Space in Göktürk mode.
pub const ORKHON_SEPARATOR: &str = "\u{205A}";

static DLL_INSTANCE: AtomicIsize = AtomicIsize::new(0);

pub fn set_dll_instance(instance: HINSTANCE) {
    DLL_INSTANCE.store(instance.0 as isize, Ordering::Relaxed);
}

pub fn dll_instance() -> HINSTANCE {
    HINSTANCE(DLL_INSTANCE.load(Ordering::Relaxed) as *mut _)
}

/// UTF-16 without a terminating NUL.
pub fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// UTF-16 with a terminating NUL, for `PCWSTR` arguments.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Registry-style `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` representation.
pub fn guid_string(g: &GUID) -> String {
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        g.data1,
        g.data2,
        g.data3,
        g.data4[0],
        g.data4[1],
        g.data4[2],
        g.data4[3],
        g.data4[4],
        g.data4[5],
        g.data4[6],
        g.data4[7]
    )
}

pub fn mode_title(mode: InputMode) -> &'static str {
    match mode {
        InputMode::Latin => "Latin (Aa)",
        InputMode::Chagatai => "Çağatayca (چ)",
        InputMode::Ottoman => "Osmanlıca (ع)",
        InputMode::Gokturk => "Göktürkçe (𐱅)",
    }
}

pub fn next_mode(mode: InputMode) -> InputMode {
    InputMode::from_u8((mode.as_u8() + 1) % 4)
}

fn read_dword(subkey: &str, name: &str) -> Option<u32> {
    let subkey = wide(subkey);
    let name = wide(name);
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    status.is_ok().then_some(value)
}

/// Last script mode chosen by the user, shared by every application.
pub fn load_saved_mode() -> Option<InputMode> {
    read_dword(SETTINGS_KEY, "Mode")
        .filter(|v| *v <= InputMode::Gokturk.as_u8() as u32)
        .map(|v| InputMode::from_u8(v as u8))
}

/// Persists the mode for other applications. Silently fails inside sandboxed
/// (AppContainer) processes, where the mode then simply stays app-local.
pub fn save_mode(mode: InputMode) {
    let subkey = wide(SETTINGS_KEY);
    let name = wide("Mode");
    let value = mode.as_u8() as u32;
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(name.as_ptr()),
            REG_DWORD.0,
            Some(&value as *const u32 as *const _),
            std::mem::size_of::<u32>() as u32,
        );
    }
}

/// Light theme for application surfaces (candidate window).
pub fn apps_use_light_theme() -> bool {
    read_dword(PERSONALIZE_KEY, "AppsUseLightTheme").unwrap_or(1) != 0
}

/// Light theme for the taskbar (input-mode tray icon).
pub fn system_uses_light_theme() -> bool {
    read_dword(PERSONALIZE_KEY, "SystemUsesLightTheme").unwrap_or(0) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_string_is_registry_formatted() {
        assert_eq!(
            guid_string(&CLSID_BITIG_TEXT_SERVICE),
            "{71EB0109-1E9E-4985-AC4A-B3A4C7330882}"
        );
    }
}
