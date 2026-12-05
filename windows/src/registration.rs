//! `regsvr32` registration: COM class, TSF language profile and categories.

use std::path::PathBuf;

use windows::core::{Error, Result, GUID, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, HMODULE};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_CLASSES_ROOT,
    KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, ITfCategoryMgr,
    ITfInputProcessorProfileMgr, GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, GUID_TFCAT_TIP_KEYBOARD,
};

use crate::globals::{
    dll_instance, guid_string, utf16, wide, CLSID_BITIG_TEXT_SERVICE, GUID_BITIG_PROFILE,
    ICON_FILE_NAME, PROFILE_DESCRIPTION, SERVICE_DESCRIPTION, TURKISH_LANGID,
};

const CATEGORIES: [GUID; 4] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, // Store apps, Start menu & Settings search
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,   // taskbar input-mode indicator
];

/// Initializes COM for the duration of registration if `regsvr32` did not.
struct ComScope(bool);

impl ComScope {
    fn enter() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        ComScope(hr.is_ok())
    }
}

impl Drop for ComScope {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn module_path() -> Result<PathBuf> {
    let mut buf = vec![0u16; 1024];
    let len = unsafe { GetModuleFileNameW(Some(HMODULE(dll_instance().0)), &mut buf) } as usize;
    if len == 0 || len >= buf.len() {
        return Err(Error::from_thread());
    }
    Ok(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

fn clsid_key() -> String {
    format!("CLSID\\{}", guid_string(&CLSID_BITIG_TEXT_SERVICE))
}

fn set_string(key: HKEY, name: Option<&str>, value: &str) -> Result<()> {
    let name = name.map(wide);
    let name_ptr = name.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr()));
    let data = wide(value);
    let bytes = unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2) };
    unsafe { RegSetValueExW(key, name_ptr, None, REG_SZ, Some(bytes)) }.ok()
}

fn create_key(parent: HKEY, path: &str) -> Result<HKEY> {
    let path = wide(path);
    let mut key = HKEY::default();
    unsafe {
        RegCreateKeyExW(
            parent,
            PCWSTR(path.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
    }
    .ok()?;
    Ok(key)
}

fn register_com_server(dll: &str) -> Result<()> {
    let clsid = create_key(HKEY_CLASSES_ROOT, &clsid_key())?;
    let result = (|| {
        set_string(clsid, None, SERVICE_DESCRIPTION)?;
        let inproc = create_key(clsid, "InprocServer32")?;
        let r = set_string(inproc, None, dll)
            .and_then(|_| set_string(inproc, Some("ThreadingModel"), "Apartment"));
        unsafe {
            let _ = RegCloseKey(inproc);
        }
        r
    })();
    unsafe {
        let _ = RegCloseKey(clsid);
    }
    result
}

fn register_profile(icon: &str) -> Result<()> {
    let profiles: ITfInputProcessorProfileMgr =
        unsafe { CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)? };
    unsafe {
        profiles.RegisterProfile(
            &CLSID_BITIG_TEXT_SERVICE,
            TURKISH_LANGID,
            &GUID_BITIG_PROFILE,
            &utf16(PROFILE_DESCRIPTION),
            &utf16(icon),
            0,
            HKL::default(),
            0,
            true,
            0,
        )
    }
}

fn register_categories() -> Result<()> {
    let categories: ITfCategoryMgr =
        unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)? };
    for category in CATEGORIES {
        unsafe {
            categories.RegisterCategory(
                &CLSID_BITIG_TEXT_SERVICE,
                &category,
                &CLSID_BITIG_TEXT_SERVICE,
            )?
        };
    }
    Ok(())
}

pub fn register() -> Result<()> {
    let _com = ComScope::enter();
    let dll = module_path()?;
    let icon = dll.with_file_name(ICON_FILE_NAME);
    register_com_server(&dll.to_string_lossy())?;
    register_profile(&icon.to_string_lossy())?;
    register_categories()
}

/// Best-effort removal of everything `register` created.
pub fn unregister() -> Result<()> {
    let _com = ComScope::enter();
    unsafe {
        if let Ok(profiles) = CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        ) {
            let _ = profiles.UnregisterProfile(
                &CLSID_BITIG_TEXT_SERVICE,
                TURKISH_LANGID,
                &GUID_BITIG_PROFILE,
                0,
            );
        }
        if let Ok(categories) =
            CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
        {
            for category in CATEGORIES {
                let _ = categories.UnregisterCategory(
                    &CLSID_BITIG_TEXT_SERVICE,
                    &category,
                    &CLSID_BITIG_TEXT_SERVICE,
                );
            }
        }
    }
    let key = wide(&clsid_key());
    let status = unsafe { RegDeleteTreeW(HKEY_CLASSES_ROOT, PCWSTR(key.as_ptr())) };
    if status.is_ok() || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        status.ok()
    }
}
