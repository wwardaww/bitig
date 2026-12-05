//! Old Turkic / Orkhon Runic (U+10C00–U+10C48) candidate generator.
//!
//! Epigraphic invariants:
//! - Strictly uses `𐰜` (`U+10C1C`, ORKHON OEK) for `ök/ük/kö/kü` — NEVER `U+10C30`.
//! - Selects back (¹) vs front (²) consonant tamgas per syllable vowel harmony.
//! - Uses Orkhon compound ligatures (`nt/nd 𐰦`, `nç 𐰨`, `lt/ld 𐰡`, `ny 𐰪`, `ñ/ng 𐰭`,
//!   `ık/kı 𐰶`, `ok/uk 𐰸`, `ök/ük 𐰜`, `iç 𐰱`).
//! - Offers authentic Orhun inscription spelling (`Orhun`) as #1 and explicit-initial-vowel
//!   modern spelling (`Yeni`) as #2 whenever they differ (e.g. `arda` -> #1 `𐰺𐰑𐰀`, #2 `𐰀𐰺𐰑𐰀`).

use crate::lexicon::bank;
use crate::normalize::{
    is_back_harmonic, is_back_vowel, is_front_vowel, is_vowel, key_ascii, key_tr, query_variants,
    to_turkish_lower,
};
use crate::Candidate;

pub const ORKHON_WORD_SEPARATOR: char = '\u{205A}'; // ⁚

mod rune {
    // 4 Vowel runes
    pub const A: char = '\u{10C00}'; // 𐰀 a, e
    pub const I: char = '\u{10C03}'; // 𐰃 ı, i
    pub const O: char = '\u{10C06}'; // 𐰆 o, u
    pub const OE: char = '\u{10C07}'; // 𐰇 ö, ü

    // 10 Back / Front consonant pairs
    pub const B1: char = '\u{10C09}'; // 𐰉 b¹
    pub const B2: char = '\u{10C0B}'; // 𐰋 b²
    pub const D1: char = '\u{10C11}'; // 𐰑 d¹
    pub const D2: char = '\u{10C13}'; // 𐰓 d²
    pub const G1: char = '\u{10C0D}'; // 𐰍 g¹ / ġ
    pub const G2: char = '\u{10C0F}'; // 𐰏 g²
    pub const K1: char = '\u{10C34}'; // 𐰴 k¹ / ḳ
    pub const K2: char = '\u{10C1A}'; // 𐰚 k²
    pub const L1: char = '\u{10C1E}'; // 𐰞 l¹
    pub const L2: char = '\u{10C20}'; // 𐰠 l²
    pub const N1: char = '\u{10C23}'; // 𐰣 n¹
    pub const N2: char = '\u{10C24}'; // 𐰤 n²
    pub const R1: char = '\u{10C3A}'; // 𐰺 r¹
    pub const R2: char = '\u{10C3C}'; // 𐰼 r²
    pub const S1: char = '\u{10C3D}'; // 𐰽 s¹
    pub const S2: char = '\u{10C3E}'; // 𐰾 s²
    pub const T1: char = '\u{10C43}'; // 𐱃 t¹
    pub const T2: char = '\u{10C45}'; // 𐱅 t²
    pub const Y1: char = '\u{10C16}'; // 𐰖 y¹
    pub const Y2: char = '\u{10C18}'; // 𐰘 y²

    // 6 Neutral consonants
    pub const CH: char = '\u{10C32}'; // 𐰲 ç
    pub const M: char = '\u{10C22}'; // 𐰢 m
    pub const P: char = '\u{10C2F}'; // 𐰯 p
    pub const SH: char = '\u{10C41}'; // 𐱁 ş
    pub const Z: char = '\u{10C14}'; // 𐰔 z
    pub const NG: char = '\u{10C2D}'; // 𐰭 ñ (ŋ)

    // Compound / ligature runes
    pub const NT: char = '\u{10C26}'; // 𐰦 nt / nd
    pub const NCH: char = '\u{10C28}'; // 𐰨 nç
    pub const LT: char = '\u{10C21}'; // 𐰡 lt / ld
    pub const NY: char = '\u{10C2A}'; // 𐰪 ny / ń
    pub const IQ: char = '\u{10C36}'; // 𐰶 ık / kı
    pub const OQ: char = '\u{10C38}'; // 𐰸 ok / uk / ko / ku
    pub const OEK: char = '\u{10C1C}'; // 𐰜 ök / ük / kö / kü (NEVER U+10C30!)
    pub const IC: char = '\u{10C31}'; // 𐰱 iç / çi
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RunesOptions {
    pub is_suffix: bool,
    pub back_vowel_context: Option<bool>,
    pub explicit_initial_ae: bool,
}

fn is_back_at_position(chars: &[char], pos: usize, fallback_back: bool) -> bool {
    // Check immediately following vowel first (onset takes its syllable's vowel)
    let mut i = pos + 1;
    while i < chars.len() {
        let ch = chars[i];
        if is_back_vowel(ch) {
            return true;
        }
        if is_front_vowel(ch) {
            return false;
        }
        if i - pos >= 2 {
            break;
        }
        i += 1;
    }
    // Preceding vowel (coda inherits its syllable's vowel)
    for &ch in chars[..pos].iter().rev() {
        if is_back_vowel(ch) {
            return true;
        }
        if is_front_vowel(ch) {
            return false;
        }
    }
    // Forward fallback anywhere in word
    for &ch in &chars[pos + 1..] {
        if is_back_vowel(ch) {
            return true;
        }
        if is_front_vowel(ch) {
            return false;
        }
    }
    fallback_back
}

fn normalize_for_runes(input: &str) -> Vec<char> {
    let lower = to_turkish_lower(input.trim());
    let raw: Vec<char> = lower.chars().collect();
    let mut chars = Vec::with_capacity(raw.len());
    let mut i = 0usize;
    while i < raw.len() {
        let ch = raw[i];
        // English / loanword digraph `wh` -> `w` (skip silent `h`, e.g. `whatsapp`)
        if ch == 'w' && raw.get(i + 1) == Some(&'h') {
            chars.push('w');
            i += 2;
            continue;
        }
        match ch {
            'ā' | 'â' => chars.push('a'),
            'ä' | 'ə' | 'ė' => chars.push('e'),
            'ī' | 'î' => chars.push('i'),
            'ū' | 'û' => chars.push('u'),
            'ġ' | 'ğ' => chars.push('g'),
            'ḳ' | 'q' | 'ḫ' | 'x' => chars.push('k'),
            'č' => chars.push('ç'),
            'š' => chars.push('ş'),
            'ŋ' | 'ń' => chars.push('ñ'),
            '-' | '+' | '\'' | '’' | 'ʿ' => {}
            c => chars.push(c),
        }
        i += 1;
    }
    chars
}

/// Converts Latin Turkic text into Unicode Orkhon Runes (`U+10C00–U+10C48`).
pub fn latin_to_orkhon_runes(latin_input: &str, opts: RunesOptions) -> String {
    let trimmed = latin_input.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    if trimmed.contains(' ') {
        let parts: Vec<String> = trimmed
            .split_whitespace()
            .map(|p| latin_to_orkhon_runes(p, opts))
            .filter(|s| !s.is_empty())
            .collect();
        return parts.join(&ORKHON_WORD_SEPARATOR.to_string());
    }

    let chars = normalize_for_runes(trimmed);
    if chars.is_empty() {
        return String::new();
    }

    let fallback_back = opts
        .back_vowel_context
        .unwrap_or_else(|| is_back_harmonic(trimmed));

    let mut out = String::with_capacity(chars.len() * 4);
    let mut vowel_count = 0usize;
    let mut seen_rounded = false;
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        let prev = if i > 0 { chars.get(i - 1).copied() } else { None };
        let next = chars.get(i + 1).copied();
        let is_first = i == 0 && !opts.is_suffix;
        let is_last = i + 1 == chars.len();
        let back = is_back_at_position(&chars, i, fallback_back);

        // 1. Compound / ligature runes
        if ch == 'n' && matches!(next, Some('t' | 'd')) {
            out.push(rune::NT);
            i += 2;
            continue;
        }
        if ch == 'n' && next == Some('ç') {
            out.push(rune::NCH);
            i += 2;
            continue;
        }
        if ch == 'l' && matches!(next, Some('t' | 'd')) {
            out.push(rune::LT);
            i += 2;
            continue;
        }
        if ch == 'n' && next == Some('y') {
            out.push(rune::NY);
            i += 2;
            continue;
        }
        if ch == 'n' && next == Some('g') {
            out.push(rune::NG);
            i += 2;
            continue;
        }

        // Back ık / kı -> 𐰶
        if (ch == 'ı' && next == Some('k')) || (ch == 'k' && next == Some('ı') && i + 2 < chars.len())
        {
            out.push(rune::IQ);
            vowel_count += 1;
            i += 2;
            continue;
        }

        // Back ok / uk -> 𐰸
        if matches!(ch, 'o' | 'u') && next == Some('k') {
            out.push(rune::OQ);
            vowel_count += 1;
            seen_rounded = true;
            i += 2;
            continue;
        }

        // Front ök / ük -> 𐰜 (U+10C1C — NEVER U+10C30!)
        if matches!(ch, 'ö' | 'ü') && next == Some('k') {
            if !is_first && vowel_count == 0 {
                // e.g. `kök` -> `𐰚𐰇𐰜`; word-initial `öküz` -> `𐰜𐰇𐰔`
                out.push(rune::OE);
                seen_rounded = true;
            }
            out.push(rune::OEK);
            vowel_count += 1;
            i += 2;
            continue;
        }

        // Word-initial iç -> 𐰱
        if ch == 'i' && next == Some('ç') && is_first {
            out.push(rune::IC);
            vowel_count += 1;
            i += 2;
            continue;
        }

        // 2. Vowels with Orkhon omission rules + hiatus & first-rounded preservation
        if is_vowel(ch) {
            vowel_count += 1;
            let in_hiatus = prev.is_some_and(is_vowel) || next.is_some_and(is_vowel);
            let write_high = is_first || is_last || (!opts.is_suffix && vowel_count == 1) || in_hiatus;
            let write_rounded = is_first
                || is_last
                || (!opts.is_suffix && (vowel_count == 1 || !seen_rounded))
                || in_hiatus;
            match ch {
                'a' | 'e' if is_last || (is_first && opts.explicit_initial_ae) => {
                    out.push(rune::A);
                }
                'ı' | 'i' if write_high => out.push(rune::I),
                'o' | 'u' if write_rounded => {
                    out.push(rune::O);
                    seen_rounded = true;
                }
                'ö' | 'ü' if write_rounded => {
                    out.push(rune::OE);
                    seen_rounded = true;
                }
                _ => {}
            }
            i += 1;
            continue;
        }

        // 3. Consonants
        match ch {
            'b' | 'v' | 'w' => out.push(if back { rune::B1 } else { rune::B2 }),
            'd' => out.push(if back { rune::D1 } else { rune::D2 }),
            'g' => out.push(if back { rune::G1 } else { rune::G2 }),
            'k' => {
                // `𐰜` (U+10C1C ORKHON OEK) ONLY on directly adjacent ö/ü (`ök/ük/kö/kü`)
                // or classical final `-ürk/-örk` (`türk -> 𐱅𐰇𐰼𐰜`), NEVER on unrounded `-ek`!
                let prev2 = if i >= 2 { chars.get(i - 2).copied() } else { None };
                let adjacent_front_rounded =
                    matches!(prev, Some('ö' | 'ü')) || matches!(next, Some('ö' | 'ü'));
                let final_oerk_cluster =
                    is_last && prev == Some('r') && matches!(prev2, Some('ö' | 'ü'));
                if !back && (adjacent_front_rounded || final_oerk_cluster) {
                    out.push(rune::OEK);
                } else {
                    out.push(if back { rune::K1 } else { rune::K2 });
                }
            }
            'h' => out.push(if back { rune::K1 } else { rune::K2 }),
            'l' => out.push(if back { rune::L1 } else { rune::L2 }),
            'n' => out.push(if back { rune::N1 } else { rune::N2 }),
            'r' => out.push(if back { rune::R1 } else { rune::R2 }),
            's' => out.push(if back { rune::S1 } else { rune::S2 }),
            't' => out.push(if back { rune::T1 } else { rune::T2 }),
            'y' => out.push(if back { rune::Y1 } else { rune::Y2 }),
            'ç' | 'c' | 'j' => out.push(rune::CH),
            'm' => out.push(rune::M),
            'p' | 'f' => out.push(rune::P),
            'ş' => out.push(rune::SH),
            'z' => out.push(rune::Z),
            'ñ' => out.push(rune::NG),
            _ => {}
        }

        i += 1;
    }

    // Defensive invariant: never emit U+10C30
    debug_assert!(!out.contains('\u{10C30}'));
    out
}

/// Curated Orhun suffix rules for inflected forms (e.g. `türkler`, `tanrım`, `dağda`).
fn try_inflected_otk(query: &str) -> Option<(String, String, String)> {
    let qt = key_tr(query);
    if qt.chars().count() < 4 {
        return None;
    }
    let lex = &bank().gokturk;

    // (Modern Turkish suffix, Orkhon suffix Latin)
    const SUFFIXES: &[(&str, &str)] = &[
        ("lar", "lar"),
        ("ler", "ler"),
        ("dan", "da"),
        ("den", "de"),
        ("tan", "ta"),
        ("ten", "te"),
        ("da", "da"),
        ("de", "de"),
        ("ta", "ta"),
        ("te", "te"),
        ("ım", "ım"),
        ("im", "im"),
        ("um", "um"),
        ("üm", "üm"),
        ("ın", "ıñ"),
        ("in", "iñ"),
        ("un", "uñ"),
        ("ün", "üñ"),
        ("ka", "ka"),
        ("ke", "ke"),
        ("ga", "ga"),
        ("ge", "ge"),
        ("dı", "dı"),
        ("di", "di"),
        ("tı", "tı"),
        ("ti", "ti"),
        ("du", "du"),
        ("dü", "dü"),
        ("tu", "tu"),
        ("tü", "tü"),
        ("m", "m"),
    ];

    for &(tr_suf, otk_suf) in SUFFIXES {
        if let Some(stem) = qt.strip_suffix(tr_suf) {
            if stem.chars().count() < 3 {
                continue;
            }
            for variant in query_variants(stem) {
                let hits = lex.lookup_exact(&variant, 2);
                if let Some(hit) = hits.first() {
                    if !hit.entry.script.is_empty() && !hit.entry.headword.contains(' ') {
                        let back = is_back_harmonic(&hit.entry.headword);
                        let suf_runes = latin_to_orkhon_runes(
                            otk_suf,
                            RunesOptions {
                                is_suffix: true,
                                back_vowel_context: Some(back),
                                explicit_initial_ae: false,
                            },
                        );
                        let combined = format!("{}{}", hit.entry.script, suf_runes);
                        let label = format!("{}+{}", hit.entry.headword, otk_suf);
                        let note = short_gloss(&hit.entry.gloss);
                        return Some((combined, label, note));
                    }
                }
            }
        }
    }
    None
}

fn short_gloss(gloss: &str) -> String {
    let trimmed = gloss.trim();
    let mut parts = trimmed.split(',');
    let first = parts.next().unwrap_or("").trim();
    if let Some(second) = parts.next() {
        let s = second.trim();
        if first.len() + s.len() < 34 {
            return format!("{first}, {s}");
        }
    }
    first.chars().take(36).collect()
}

/// Generates ranked Göktürkçe (Old Turkic / Orkhon Runic) IME candidates.
pub fn candidates_for(input: &str, max_candidates: usize) -> Vec<Candidate> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let lex = &bank().gokturk;
    let mut out: Vec<Candidate> = Vec::with_capacity(max_candidates);

    let push_unique = |list: &mut Vec<Candidate>, text: String, label: String, note: String| {
        if text.is_empty() || list.len() >= max_candidates {
            return;
        }
        // Final hard invariant: never return U+10C30
        let safe_text = if text.contains('\u{10C30}') {
            text.replace('\u{10C30}', "\u{10C1C}")
        } else {
            text
        };
        if !list.iter().any(|c| c.text == safe_text) {
            list.push(Candidate {
                text: safe_text,
                label,
                note,
            });
        }
    };

    // 1. Curated epigraphic forms & exact lexicon matches across Turkish / Azeri / ASCII variants
    let qa = key_ascii(trimmed);
    if qa == "okuz" {
        push_unique(
            &mut out,
            "𐰜𐰇𐰔".to_string(),
            "öküz".to_string(),
            "öküz (Orhun OEK imlâsı)".to_string(),
        );
    }
    let mut exact_hits = Vec::new();
    for variant in query_variants(trimmed) {
        let hits = lex.lookup_exact(&variant, 6);
        for hit in hits {
            if !exact_hits
                .iter()
                .any(|existing: &crate::lexicon::LexHit<'_>| {
                    existing.entry.script == hit.entry.script
                        && existing.entry.headword == hit.entry.headword
                })
            {
                exact_hits.push(hit);
            }
        }
    }
    exact_hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.entry.source_mask.cmp(&a.entry.source_mask))
    });

    // Keep top exact lexicon entries (skipping low-confidence ASCII-only duplicates like `turk` -> 𐱃𐰆𐰺𐰴 behind canonical `türk` -> 𐱅𐰇𐰼𐰜)
    for hit in exact_hits.iter().take(4) {
        if !hit.entry.script.is_empty() {
            push_unique(
                &mut out,
                hit.entry.script.clone(),
                hit.entry.headword.clone(),
                short_gloss(&hit.entry.gloss),
            );
        }
    }

    // 2. Inflected stem + Orkhon suffix composition
    if let Some((text, label, note)) = try_inflected_otk(trimmed) {
        push_unique(&mut out, text, label, note);
    }

    // 3. Phonetic / epigraphic Orhun engine (authentic Orhun #1 + modern Yeni #2 if different)
    // Especially crucial for proper nouns & OOV words (e.g. `arda` -> 1 `𐰺𐰑𐰀 (Orhun)`, 2 `𐰀𐰺𐰑𐰀 (Yeni)`).
    let orhun = latin_to_orkhon_runes(
        trimmed,
        RunesOptions {
            is_suffix: false,
            back_vowel_context: None,
            explicit_initial_ae: false,
        },
    );
    let yeni = latin_to_orkhon_runes(
        trimmed,
        RunesOptions {
            is_suffix: false,
            back_vowel_context: None,
            explicit_initial_ae: true,
        },
    );

    if !orhun.is_empty() {
        push_unique(
            &mut out,
            orhun.clone(),
            "Orhun".to_string(),
            "Orhun yazıt imlâsı".to_string(),
        );
    }
    if !yeni.is_empty() && yeni != orhun {
        push_unique(
            &mut out,
            yeni,
            "Yeni".to_string(),
            "Açık ünlülü yazım".to_string(),
        );
    }

    // 4. Prefix completions from the 1,690-entry lexicon (strictly position #2+ and len >= 3)
    if qa.len() >= 3 && out.len() < max_candidates {
        for hit in lex.lookup_prefix(trimmed, 5) {
            if !hit.entry.script.is_empty() {
                push_unique(
                    &mut out,
                    hit.entry.script.clone(),
                    hit.entry.headword.clone(),
                    short_gloss(&hit.entry.gloss),
                );
            }
        }
    }

    out
}
