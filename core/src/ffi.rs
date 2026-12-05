//! Safe C-ABI (`extern "C"`) bindings matching `include/bitig.h`.
//!
//! Shared across Linux IBus (Python `ctypes`), macOS `InputMethodKit` (Swift),
//! Windows TSF, Android JNI, and iOS XCFramework.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::{ImeSession, InputMode};

/// Opaque C handle wrapping a stateful [`ImeSession`].
pub struct BitigEngine {
    session: ImeSession,
}

fn into_c_string(s: String) -> *mut c_char {
    let sanitized = if s.as_bytes().contains(&0) {
        s.replace('\0', "")
    } else {
        s
    };
    match CString::new(sanitized) {
        Ok(cstr) => cstr.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Allocates a new stateful Bitig IME engine session.
#[no_mangle]
pub extern "C" fn bitig_engine_new() -> *mut BitigEngine {
    // Eagerly warm the lexicon bank so the very first keystroke is <1ms.
    let _ = crate::lexicon::bank();
    Box::into_raw(Box::new(BitigEngine {
        session: ImeSession::new(),
    }))
}

/// Frees an engine allocated by [`bitig_engine_new`]. Safe with NULL.
///
/// # Safety
/// `engine` must be either NULL or a pointer previously returned by `bitig_engine_new`
/// that has not yet been freed.
#[no_mangle]
pub unsafe extern "C" fn bitig_engine_free(engine: *mut BitigEngine) {
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

/// Sets the active script mode (`0=Latin, 1=Chagatai, 2=Ottoman, 3=Gokturk`).
///
/// # Safety
/// `engine` must be NULL or a valid pointer from `bitig_engine_new`.
#[no_mangle]
pub unsafe extern "C" fn bitig_set_mode(engine: *mut BitigEngine, mode: u8) {
    if let Some(eng) = engine.as_mut() {
        eng.session.set_mode(InputMode::from_u8(mode));
    }
}

/// Returns the active script mode (`0..3`). Returns `0` (`Latin`) if `engine` is NULL.
///
/// # Safety
/// `engine` must be NULL or a valid pointer from `bitig_engine_new`.
#[no_mangle]
pub unsafe extern "C" fn bitig_get_mode(engine: *const BitigEngine) -> u8 {
    match engine.as_ref() {
        Some(eng) => eng.session.mode().as_u8(),
        None => InputMode::Latin.as_u8(),
    }
}

/// Pushes a UTF-8 string into the preedit buffer and refreshes candidates.
///
/// # Safety
/// `engine` must be NULL or valid. `text` must be NULL or a valid NUL-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn bitig_push_utf8(engine: *mut BitigEngine, text: *const c_char) -> bool {
    let Some(eng) = engine.as_mut() else {
        return false;
    };
    if text.is_null() {
        return false;
    }
    let Ok(utf8) = CStr::from_ptr(text).to_str() else {
        return false;
    };
    eng.session.push_str(utf8)
}

/// Deletes the last Unicode character from the preedit buffer and refreshes candidates.
///
/// # Safety
/// `engine` must be NULL or valid.
#[no_mangle]
pub unsafe extern "C" fn bitig_backspace(engine: *mut BitigEngine) -> bool {
    match engine.as_mut() {
        Some(eng) => eng.session.backspace(),
        None => false,
    }
}

/// Clears the preedit buffer and candidates.
///
/// # Safety
/// `engine` must be NULL or valid.
#[no_mangle]
pub unsafe extern "C" fn bitig_clear(engine: *mut BitigEngine) {
    if let Some(eng) = engine.as_mut() {
        eng.session.clear();
    }
}

/// Moves candidate selection by `delta` with wrap-around.
///
/// # Safety
/// `engine` must be NULL or valid.
#[no_mangle]
pub unsafe extern "C" fn bitig_move_selection(engine: *mut BitigEngine, delta: i32) -> bool {
    match engine.as_mut() {
        Some(eng) => eng.session.move_selection(delta),
        None => false,
    }
}

/// Serializes the current preedit & candidate state to JSON.
/// Caller must free the returned pointer with [`bitig_string_free`].
///
/// # Safety
/// `engine` must be NULL or valid.
#[no_mangle]
pub unsafe extern "C" fn bitig_get_preedit_json(engine: *const BitigEngine) -> *mut c_char {
    let Some(eng) = engine.as_ref() else {
        return into_c_string(
            r#"{"preedit":"","mode":"latin","mode_id":0,"selected_index":0,"candidates":[]}"#
                .to_string(),
        );
    };
    let state = eng.session.state();
    let json = serde_json::to_string(&state).unwrap_or_else(|_| {
        r#"{"preedit":"","mode":"latin","mode_id":0,"selected_index":0,"candidates":[]}"#
            .to_string()
    });
    into_c_string(json)
}

/// Commits the candidate at `index` and clears the preedit buffer.
/// Caller must free the returned pointer with [`bitig_string_free`].
///
/// # Safety
/// `engine` must be NULL or valid.
#[no_mangle]
pub unsafe extern "C" fn bitig_select_index(engine: *mut BitigEngine, index: usize) -> *mut c_char {
    let Some(eng) = engine.as_mut() else {
        return into_c_string(String::new());
    };
    into_c_string(eng.session.select_index(index))
}

/// Commits the currently selected candidate (or raw preedit) and clears the preedit buffer.
/// Caller must free the returned pointer with [`bitig_string_free`].
///
/// # Safety
/// `engine` must be NULL or valid.
#[no_mangle]
pub unsafe extern "C" fn bitig_commit_raw(engine: *mut BitigEngine) -> *mut c_char {
    let Some(eng) = engine.as_mut() else {
        return into_c_string(String::new());
    };
    into_c_string(eng.session.commit_raw())
}

/// Frees a C string allocated by this library. Safe with NULL.
///
/// # Safety
/// `ptr` must be NULL or a pointer previously returned by a `bitig_*` string-returning function.
#[no_mangle]
pub unsafe extern "C" fn bitig_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}
