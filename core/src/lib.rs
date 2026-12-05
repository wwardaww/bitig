//! **Bitig** (`bitig-core`)
//!
//! Cross-platform, layout-agnostic, 100% offline Turkic Input Method Engine (IME) core
//! for Classical Chagatai, Ottoman Turkish, and Old Turkic (Orkhon Runes).

pub mod chagatai;
pub mod ffi;
pub mod gokturk;
pub mod lexicon;
pub mod normalize;
pub mod ottoman;

use serde::{Deserialize, Serialize};

pub const MAX_CANDIDATES: usize = 9;

/// Active script output mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum InputMode {
    Latin = 0,
    Chagatai = 1,
    Ottoman = 2,
    Gokturk = 3,
}

impl InputMode {
    pub fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Chagatai,
            2 => Self::Ottoman,
            3 => Self::Gokturk,
            _ => Self::Latin,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Latin => "latin",
            Self::Chagatai => "chagatai",
            Self::Ottoman => "ottoman",
            Self::Gokturk => "gokturk",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Latin => "Aa",
            Self::Chagatai => "چ",
            Self::Ottoman => "ع",
            Self::Gokturk => "𐱅",
        }
    }
}

/// A single IME candidate presented in the OS lookup popup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    /// Target script text to commit when selected (e.g. `یاخشی`, `طاغ`, `𐱅𐰇𐰼𐰜`).
    pub text: String,
    /// Short Latin/script tag (e.g. `yaḫşı`, `dağ`, `Orhun`, `Yeni`).
    pub label: String,
    /// Brief Turkish disambiguation gloss (e.g. `yara, keder`, `Orhun yazıt imlâsı`).
    pub note: String,
}

/// Snapshot of the active composition state serialized across FFI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreeditState {
    pub preedit: String,
    pub mode: &'static str,
    pub mode_id: u8,
    pub selected_index: usize,
    pub candidates: Vec<Candidate>,
}

/// Stateless candidate lookup helper for any mode.
pub fn lookup_candidates(mode: InputMode, input: &str, max_candidates: usize) -> Vec<Candidate> {
    let limit = max_candidates.clamp(1, 20);
    match mode {
        InputMode::Latin => Vec::new(),
        InputMode::Chagatai => chagatai::candidates_for(input, limit),
        InputMode::Ottoman => ottoman::candidates_for(input, limit),
        InputMode::Gokturk => gokturk::candidates_for(input, limit),
    }
}

/// Stateful per-context IME session managing preedit buffer, active mode,
/// candidate list, and cursor selection.
#[derive(Debug, Clone)]
pub struct ImeSession {
    mode: InputMode,
    preedit: String,
    candidates: Vec<Candidate>,
    selected_index: usize,
}

impl Default for ImeSession {
    fn default() -> Self {
        Self::new()
    }
}

impl ImeSession {
    pub fn new() -> Self {
        Self {
            mode: InputMode::Chagatai,
            preedit: String::new(),
            candidates: Vec::new(),
            selected_index: 0,
        }
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: InputMode) {
        self.mode = mode;
        if mode == InputMode::Latin {
            self.clear();
        } else {
            self.refresh_candidates();
        }
    }

    pub fn preedit(&self) -> &str {
        &self.preedit
    }

    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    /// Appends UTF-8 input into the preedit buffer and recomputes candidates.
    /// Returns `false` in `Latin` mode (pass-through) or if input is empty.
    pub fn push_str(&mut self, text: &str) -> bool {
        if self.mode == InputMode::Latin || text.is_empty() {
            return false;
        }
        // Cap absurdly long preedit buffers to keep latency bounded under fuzzing
        if self.preedit.chars().count() >= 96 {
            return false;
        }
        self.preedit.push_str(text);
        self.selected_index = 0;
        self.refresh_candidates();
        true
    }

    /// Removes the last character from the preedit buffer and refreshes candidates.
    pub fn backspace(&mut self) -> bool {
        if self.preedit.pop().is_some() {
            self.selected_index = 0;
            self.refresh_candidates();
            true
        } else {
            false
        }
    }

    /// Clears the active preedit buffer and candidate list.
    pub fn clear(&mut self) {
        self.preedit.clear();
        self.candidates.clear();
        self.selected_index = 0;
    }

    /// Moves the highlighted candidate index with wrap-around.
    pub fn move_selection(&mut self, delta: i32) -> bool {
        let len = self.candidates.len();
        if len == 0 {
            return false;
        }
        let len_i64 = len as i64;
        let next = (self.selected_index as i64 + delta as i64).rem_euclid(len_i64);
        self.selected_index = next as usize;
        true
    }

    /// Selects a specific 0-based candidate index, clears preedit, and returns commit text.
    pub fn select_index(&mut self, index: usize) -> String {
        let committed = self
            .candidates
            .get(index)
            .or_else(|| self.candidates.get(self.selected_index))
            .map(|c| c.text.clone())
            .unwrap_or_else(|| self.preedit.clone());
        self.clear();
        committed
    }

    /// Commits the currently highlighted candidate (or raw preedit if none) and clears preedit.
    pub fn commit_raw(&mut self) -> String {
        let committed = self
            .candidates
            .get(self.selected_index)
            .map(|c| c.text.clone())
            .unwrap_or_else(|| self.preedit.clone());
        self.clear();
        committed
    }

    pub fn state(&self) -> PreeditState {
        PreeditState {
            preedit: self.preedit.clone(),
            mode: self.mode.as_str(),
            mode_id: self.mode.as_u8(),
            selected_index: self.selected_index,
            candidates: self.candidates.clone(),
        }
    }

    fn refresh_candidates(&mut self) {
        if self.preedit.is_empty() || self.mode == InputMode::Latin {
            self.candidates.clear();
            self.selected_index = 0;
            return;
        }
        self.candidates = lookup_candidates(self.mode, &self.preedit, MAX_CANDIDATES);
        if self.selected_index >= self.candidates.len() {
            self.selected_index = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, CString};
    use std::time::Instant;

    #[test]
    fn embedded_lexicons_load_all_entries_cleanly() {
        let b = lexicon::bank();
        assert_eq!(b.chagatai.len(), 10_489);
        assert_eq!(b.ottoman.len(), 17_542);
        assert_eq!(b.gokturk.len(), 1_690);
        assert_eq!(b.chagatai.len() + b.ottoman.len() + b.gokturk.len(), 29_721);
        // Verify corrupted OCR entry `yoksa -> بوقسه` was purged
        assert!(!b
            .ottoman
            .entries
            .iter()
            .any(|e| e.headword == "yoksa" && e.script == "بوقسه"));
    }

    #[test]
    fn gokturk_epigraphic_accuracy_and_zero_u10c30() {
        // Verify zero U+10C30 across the entire embedded Old Turkic lexicon
        for entry in &lexicon::bank().gokturk.entries {
            assert!(
                !entry.script.contains('\u{10C30}'),
                "Found forbidden U+10C30 in entry {}",
                entry.headword
            );
        }

        // türk & ASCII turk -> 𐱅𐰇𐰼𐰜 (contains U+10C1C, never U+10C30)
        for q in ["türk", "turk", "TÜRK"] {
            let cands = lookup_candidates(InputMode::Gokturk, q, 9);
            assert!(!cands.is_empty(), "No candidates for {q}");
            assert_eq!(cands[0].text, "𐱅𐰇𐰼𐰜", "Failed for {q}");
            assert!(cands[0].text.contains('\u{10C1C}'));
            assert!(!cands[0].text.contains('\u{10C30}'));
        }

        // tanrı / tenri / teñri -> 𐱅𐰭𐰼𐰃
        for q in ["tanrı", "tanri", "tenri", "teñri"] {
            let cands = lookup_candidates(InputMode::Gokturk, q, 9);
            assert_eq!(cands[0].text, "𐱅𐰭𐰼𐰃", "Failed for {q}");
        }

        // millet / budun -> 𐰉𐰆𐰑𐰣
        for q in ["millet", "budun"] {
            let cands = lookup_candidates(InputMode::Gokturk, q, 9);
            assert_eq!(cands[0].text, "𐰉𐰆𐰑𐰣", "Failed for {q}");
        }

        // Proper noun `arda` -> #1 Orhun `𐰺𐰑𐰀`, #2 Yeni `𐰀𐰺𐰑𐰀`
        let arda = lookup_candidates(InputMode::Gokturk, "arda", 9);
        assert!(arda.len() >= 2);
        assert_eq!(arda[0].text, "𐰺𐰑𐰀");
        assert_eq!(arda[0].label, "Orhun");
        assert_eq!(arda[1].text, "𐰀𐰺𐰑𐰀");
        assert_eq!(arda[1].label, "Yeni");

        // Regression: `whatsapp` -> starts with 𐰉 (w/wh -> 𐰉, never 𐰴)
        let wa = lookup_candidates(InputMode::Gokturk, "whatsapp", 9);
        assert_eq!(wa[0].text, "𐰉𐱃𐰽𐰯𐰯");
        assert!(wa[0].text.starts_with('𐰉'));
        assert!(!wa[0].text.contains('𐰴'));

        // Regression: `android` preserves rounded `o` + hiatus `i`
        let android = lookup_candidates(InputMode::Gokturk, "android", 9);
        assert!(android.len() >= 2);
        assert_eq!(android[0].text, "𐰦𐰺𐰆𐰃𐰓");
        assert_eq!(android[0].label, "Orhun");
        assert_eq!(android[1].text, "𐰀𐰦𐰺𐰆𐰃𐰓");
        assert_eq!(android[1].label, "Yeni");

        // Regression: `gözükecek` -> 𐰏𐰇𐰔𐰜𐰲𐰚 (first ük = 𐰜, final ek = 𐰚!)
        let goz = lookup_candidates(InputMode::Gokturk, "gözükecek", 9);
        assert_eq!(goz[0].text, "𐰏𐰇𐰔𐰜𐰲𐰚");
        assert!(!goz[0].text.contains('\u{10C30}'));

        // Regression: `gök` -> 𐰚𐰇𐰜, `öküz` -> 𐰜𐰇𐰔
        assert_eq!(lookup_candidates(InputMode::Gokturk, "gök", 9)[0].text, "𐰚𐰇𐰜");
        assert_eq!(lookup_candidates(InputMode::Gokturk, "öküz", 9)[0].text, "𐰜𐰇𐰔");

        // Regression: `mesaj` -> #1 classical `𐰽𐰉` (sab), #2 phonetic `𐰢𐰽𐰲` (j -> 𐰲)
        let mesaj = lookup_candidates(InputMode::Gokturk, "mesaj", 9);
        assert!(mesaj.len() >= 2);
        assert_eq!(mesaj[0].text, "𐰽𐰉");
        assert_eq!(mesaj[1].text, "𐰢𐰽𐰲");
    }

    #[test]
    fn ottoman_homographs_and_oguz_morphology() {
        // dağ & ASCII dag -> #1 طاغ (dağ), #2 داغ (yara/keder)
        for q in ["dağ", "dag"] {
            let cands = lookup_candidates(InputMode::Ottoman, q, 9);
            assert!(cands.len() >= 2, "Expected homographs for {q}");
            assert_eq!(cands[0].text, "طاغ");
            assert_eq!(cands[1].text, "داغ");
        }

        assert_eq!(lookup_candidates(InputMode::Ottoman, "hoş", 9)[0].text, "خوش");
        assert_eq!(lookup_candidates(InputMode::Ottoman, "su", 9)[0].text, "صو");
        assert_eq!(lookup_candidates(InputMode::Ottoman, "kitap", 9)[0].text, "كتاب");

        // gönül / gonul -> #1 كوكل, #2 گوڭل
        for q in ["gönül", "gonul"] {
            let cands = lookup_candidates(InputMode::Ottoman, q, 9);
            assert_eq!(cands[0].text, "كوكل", "Failed #1 for {q}");
            assert_eq!(cands[1].text, "گوڭل", "Failed #2 for {q}");
        }

        // Azerbaijani layout inputs (`gözəl`, `məktəb`)
        assert_eq!(lookup_candidates(InputMode::Ottoman, "gözəl", 9)[0].text, "كوزل");
        assert_eq!(lookup_candidates(InputMode::Ottoman, "məktəb", 9)[0].text, "مكتب");

        // Productive Oğuz inflections
        assert!(lookup_candidates(InputMode::Ottoman, "geliyor", 9)
            .iter()
            .any(|c| c.text == "كلیور"));
        assert!(lookup_candidates(InputMode::Ottoman, "dağdan", 9)
            .iter()
            .any(|c| c.text == "طاغدن"));
        assert!(lookup_candidates(InputMode::Ottoman, "güzeldir", 9)
            .iter()
            .any(|c| c.text == "كوزلدر"));
        assert!(lookup_candidates(InputMode::Ottoman, "kitaplar", 9)
            .iter()
            .any(|c| c.text == "كتابلر"));

        // Pronouns sana/bana (canonical ك / ڭ ahead of Sana'a city صنعا)
        let sana = lookup_candidates(InputMode::Ottoman, "sana", 9);
        assert_eq!(sana[0].text, "سكا");
        assert_eq!(sana[1].text, "سڭا");
        let bana = lookup_candidates(InputMode::Ottoman, "bana", 9);
        assert_eq!(bana[0].text, "بكا");
        assert_eq!(bana[1].text, "بڭا");

        // OOV phonetic transliteration uses ه for h (never ح): helikopter -> هلیكوپتر
        let heli = lookup_candidates(InputMode::Ottoman, "helikopter", 9);
        assert_eq!(heli[0].text, "هلیكوپتر");

        // Regression: yoksa (OCR typo بوقسه removed), da/de, ama
        let yoksa = lookup_candidates(InputMode::Ottoman, "yoksa", 9);
        assert_eq!(yoksa[0].text, "یوقسه");
        assert!(!yoksa.iter().any(|c| c.text == "بوقسه"));

        let da = lookup_candidates(InputMode::Ottoman, "da", 9);
        assert_eq!(da[0].text, "ده");
        assert_eq!(da[1].text, "دخی");
        assert_eq!(lookup_candidates(InputMode::Ottoman, "de", 9)[0].text, "ده");

        let ama = lookup_candidates(InputMode::Ottoman, "ama", 9);
        assert_eq!(ama[0].text, "اما");
        assert_eq!(ama[1].text, "اعمی");

        // Regression: OOV prefix-completion trap (`logo` must NOT rank `لغوفت` #1)
        let logo = lookup_candidates(InputMode::Ottoman, "logo", 9);
        assert!(logo[0].text == "لوكو" || logo[0].text == "لوگو");
        assert_ne!(logo[0].text, "لغوفت");

        // Regression: `s` -> `س` (NEVER `ص`) in OOV fallback & suffixes
        let maskotu = lookup_candidates(InputMode::Ottoman, "maskotu", 9);
        assert_eq!(maskotu[0].text, "ماسقوتو");
        assert!(!maskotu[0].text.contains('ص'));

        let koysak = lookup_candidates(InputMode::Ottoman, "koysak", 9);
        assert_eq!(koysak[0].text, "قویساق");
        assert!(!koysak[0].text.contains('ص'));

        let github = lookup_candidates(InputMode::Ottoman, "github", 9);
        assert!(github[0].text == "كیتهوب" || github[0].text == "گیتهوب");
        assert!(!github[0].text.contains('ح'));
    }

    #[test]
    fn chagatai_karluk_turkish_azeri_and_ascii_inputs() {
        // yaxşı / yaxsi / yaḫşı -> #1 یاخشی, #2 یخشی, #3 یاخشیلیق
        for q in ["yaxşı", "yaxsi", "yaḫşı"] {
            let cands = lookup_candidates(InputMode::Chagatai, q, 9);
            assert!(cands.len() >= 3, "Expected >=3 candidates for {q}");
            assert_eq!(cands[0].text, "یاخشی", "Failed #1 for {q}");
            assert_eq!(cands[1].text, "یخشی", "Failed #2 for {q}");
            assert_eq!(cands[2].text, "یاخشیلیق", "Failed #3 for {q}");
        }

        // gönül / gonul / konul / köñül -> #1 كوڭول
        for q in ["gönül", "gonul", "konul", "köñül"] {
            let cands = lookup_candidates(InputMode::Chagatai, q, 9);
            assert_eq!(cands[0].text, "كوڭول", "Failed #1 for {q}");
        }

        // geldi / keldi -> #1 كەلدی
        for q in ["geldi", "keldi"] {
            let cands = lookup_candidates(InputMode::Chagatai, q, 9);
            assert_eq!(cands[0].text, "كەلدی", "Failed #1 for {q}");
        }

        // Turkish Q inputs: yağız, çağatay + Azerbaijani gözəl, məktəb
        assert_eq!(lookup_candidates(InputMode::Chagatai, "çağatay", 9)[0].text, "چاغاتای");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "cagatay", 9)[0].text, "چاغاتای");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "yağız", 9)[0].text, "یاغیز");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "gözəl", 9)[0].text, "گوزەل");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "məktəb", 9)[0].text, "مەكتەب");

        // Productive Karluk suffixes (-lar/-ler, -dın/-din, -ġa/-ge)
        assert!(lookup_candidates(InputMode::Chagatai, "gönülden", 9)
            .iter()
            .any(|c| c.text == "كوڭولدین"));
        assert!(lookup_candidates(InputMode::Chagatai, "gönüller", 9)
            .iter()
            .any(|c| c.text == "كوڭوللەر"));
        assert_eq!(
            lookup_candidates(InputMode::Chagatai, "onuda", 9)[0].text,
            "آنیدا"
        );

        // Regression: prefix-completion trap on short/OOV inputs
        assert_eq!(lookup_candidates(InputMode::Chagatai, "ha", 9)[0].text, "ها");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "bi", 9)[0].text, "بی");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "he", 9)[0].text, "هە");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "me", 9)[0].text, "مە");
        assert_eq!(lookup_candidates(InputMode::Chagatai, "ma", 9)[0].text, "ما");
        assert_eq!(
            lookup_candidates(InputMode::Chagatai, "çeviri", 9)[0].text,
            "چەویری"
        );
        assert_eq!(
            lookup_candidates(InputMode::Chagatai, "ceviri", 9)[0].text,
            "چەویری"
        );

        // Regression: de/da, unutma, gibi, ayrıca, gerek
        let de = lookup_candidates(InputMode::Chagatai, "de", 9);
        assert_eq!(de[0].text, "دە");
        assert_eq!(de[1].text, "داغی");
        let da = lookup_candidates(InputMode::Chagatai, "da", 9);
        assert_eq!(da[0].text, "دا");
        assert_eq!(da[1].text, "داغی");

        assert_eq!(
            lookup_candidates(InputMode::Chagatai, "unutma", 9)[0].text,
            "اونوتما"
        );
        let gibi = lookup_candidates(InputMode::Chagatai, "gibi", 9);
        assert_eq!(gibi[0].text, "کیبی");
        assert_eq!(gibi[1].text, "ینکلیغ");

        for q in ["ayrıca", "ayrica"] {
            assert_eq!(
                lookup_candidates(InputMode::Chagatai, q, 9)[0].text,
                "آیریجا",
                "Failed for {q}"
            );
        }
        let gerek = lookup_candidates(InputMode::Chagatai, "gerek", 9);
        assert_eq!(gerek[0].text, "كەرەك");
        assert_eq!(gerek[1].text, "کیراک");
    }

    #[test]
    fn ffi_lifecycle_memory_safety_and_latency() {
        // Null pointer safety checks
        unsafe {
            assert_eq!(ffi::bitig_get_mode(std::ptr::null()), 0);
            assert!(!ffi::bitig_push_utf8(
                std::ptr::null_mut(),
                std::ptr::null()
            ));
            assert!(!ffi::bitig_backspace(std::ptr::null_mut()));
            ffi::bitig_clear(std::ptr::null_mut());
            ffi::bitig_engine_free(std::ptr::null_mut());
            ffi::bitig_string_free(std::ptr::null_mut());
        }

        unsafe {
            let eng = ffi::bitig_engine_new();
            assert!(!eng.is_null());

            // Latin pass-through
            ffi::bitig_set_mode(eng, 0);
            assert_eq!(ffi::bitig_get_mode(eng), 0);
            let a = CString::new("a").expect("static cstr");
            assert!(!ffi::bitig_push_utf8(eng, a.as_ptr()));

            // Switch to Chagatai and type "yaxşı"
            ffi::bitig_set_mode(eng, 1);
            assert_eq!(ffi::bitig_get_mode(eng), 1);
            let w = CString::new("yaxşı").expect("static cstr");
            let t0 = Instant::now();
            assert!(ffi::bitig_push_utf8(eng, w.as_ptr()));
            let elapsed = t0.elapsed();
            assert!(
                elapsed.as_millis() < 5,
                "Candidate lookup took too long: {elapsed:?}"
            );

            let json_ptr = ffi::bitig_get_preedit_json(eng);
            assert!(!json_ptr.is_null());
            let json_str = CStr::from_ptr(json_ptr).to_str().expect("valid utf8");
            assert!(json_str.contains("یاخشی"));
            assert!(json_str.contains("یخشی"));
            assert!(json_str.contains("یاخشیلیق"));
            ffi::bitig_string_free(json_ptr);

            // Select candidate #0 and verify preedit cleared
            let commit_ptr = ffi::bitig_select_index(eng, 0);
            let committed = CStr::from_ptr(commit_ptr).to_str().expect("valid utf8");
            assert_eq!(committed, "یاخشی");
            ffi::bitig_string_free(commit_ptr);

            // Switch to Gokturk and test backspace + arda
            ffi::bitig_set_mode(eng, 3);
            let arda_typo = CString::new("ardax").expect("static cstr");
            assert!(ffi::bitig_push_utf8(eng, arda_typo.as_ptr()));
            assert!(ffi::bitig_backspace(eng));
            let c1 = ffi::bitig_select_index(eng, 1);
            assert_eq!(CStr::from_ptr(c1).to_str().expect("utf8"), "𐰀𐰺𐰑𐰀");
            ffi::bitig_string_free(c1);

            ffi::bitig_engine_free(eng);
        }
    }

    #[test]
    fn session_navigation_prefix_and_sub_ms_latency() {
        // Warm up lexicons
        let _ = lexicon::bank();

        let mut session = ImeSession::new();
        session.set_mode(InputMode::Ottoman);
        assert!(session.push_str("dağ"));
        assert!(session.candidates().len() >= 2);
        assert_eq!(session.selected_index(), 0);
        assert!(session.move_selection(1));
        assert_eq!(session.selected_index(), 1);
        let committed = session.commit_raw();
        assert_eq!(committed, "داغ");
        assert!(session.preedit().is_empty());

        // Prefix completion test
        let pref = lookup_candidates(InputMode::Ottoman, "kita", 9);
        assert!(pref.iter().any(|c| c.text == "كتاب"));

        // Sub-millisecond average latency across 100 lookups
        let queries = [
            (InputMode::Chagatai, "yaxşı"),
            (InputMode::Chagatai, "gonul"),
            (InputMode::Ottoman, "dağ"),
            (InputMode::Ottoman, "mektep"),
            (InputMode::Gokturk, "türk"),
            (InputMode::Gokturk, "arda"),
            (InputMode::Gokturk, "tenri"),
            (InputMode::Chagatai, "gözəl"),
            (InputMode::Ottoman, "gönlüm"),
            (InputMode::Chagatai, "geldi"),
        ];
        let t0 = Instant::now();
        for _ in 0..10 {
            for (mode, q) in queries {
                let c = lookup_candidates(mode, q, 9);
                assert!(!c.is_empty());
            }
        }
        let elapsed = t0.elapsed();
        let avg_us = elapsed.as_micros() / 100;
        assert!(
            avg_us < 1_000,
            "Average lookup latency should be < 1ms, got {avg_us} µs"
        );
    }
}
