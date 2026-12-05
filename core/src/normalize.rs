//! Layout-agnostic Turkic input normalization & phonology utilities.
//!
//! Supports Turkish Q, Turkish F, Azerbaijani (`ə, x, q`), scholarly Turkology
//! transcription (`ñ, ḫ, ġ, ḳ, â, î, û, ė, ā, ī, ū`), and plain ASCII fallback
//! (`gonul`, `yaxsi`, `turk`, `tenri`, `dag`, `cagatay`).

/// Turkish-aware lowercase conversion (`İ -> i`, `I -> ı`, `Ə -> ə`, etc.).
pub fn to_turkish_lower(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            'İ' => out.push('i'),
            'I' => out.push('ı'),
            'Ə' => out.push('ə'),
            'Ç' => out.push('ç'),
            'Ğ' => out.push('ğ'),
            'Ö' => out.push('ö'),
            'Ş' => out.push('ş'),
            'Ü' => out.push('ü'),
            'Ñ' => out.push('ñ'),
            'Ḫ' => out.push('ḫ'),
            'Ġ' => out.push('ġ'),
            'Ḳ' => out.push('ḳ'),
            'Â' => out.push('â'),
            'Î' => out.push('î'),
            'Û' => out.push('û'),
            _ => {
                for lc in ch.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}

/// Normalizes a query or lexicon key into Turkish-preserving canonical form.
/// Preserves `ç, ğ, ı, i, ö, ş, ü` while normalizing Azeri (`ə, x, q`) and
/// scholarly transcription (`â, î, û, ė, ḫ, ġ, ḳ, ñ`).
pub fn key_tr(input: &str) -> String {
    let lower = to_turkish_lower(input.trim());
    let mut out = String::with_capacity(lower.len());
    for ch in lower.chars() {
        match ch {
            'â' | 'ā' | 'à' | 'á' => out.push('a'),
            'ä' | 'ə' | 'ė' | 'é' | 'è' => out.push('e'),
            'î' | 'ī' | 'ï' => out.push('i'),
            'û' | 'ū' => out.push('u'),
            'ô' | 'ō' => out.push('o'),
            'ḳ' | 'q' => out.push('k'),
            'ġ' => out.push('ğ'),
            'ḫ' | 'x' | 'ḥ' => out.push('h'),
            'č' => out.push('ç'),
            'š' => out.push('ş'),
            'ñ' | 'ŋ' | 'ń' => out.push('n'),
            'w' => out.push('v'),
            'ʿ' | '‘' | '’' | '\'' | '-' | '+' => {}
            c if c.is_alphanumeric() || c == ' ' => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// Folds any Turkic / Turkish / Azerbaijani / scholarly string into plain ASCII `[a-z0-9 ]`.
/// Guarantees that `gonul` matches `gönül`, `yaxsi` matches `yaxşı`/`yaḫşı`,
/// `turk` matches `türk`, `tenri` matches `teñri`, `dag` matches `dağ`.
pub fn key_ascii(input: &str) -> String {
    let tr = key_tr(input);
    let mut out = String::with_capacity(tr.len());
    for ch in tr.chars() {
        match ch {
            'ç' => out.push('c'),
            'ğ' => out.push('g'),
            'ı' => out.push('i'),
            'ö' => out.push('o'),
            'ş' => out.push('s'),
            'ü' => out.push('u'),
            c => out.push(c),
        }
    }
    out
}

/// Expands cross-Turkic orthographic/phonological variants for a normalized Turkish key
/// (e.g. Azerbaijani `gözəl` -> `güzel`, `məktəb` -> `mektep`, Karluk `konul` -> `gönül`,
/// `kel` -> `gel`, `kitab` -> `kitap`).
pub fn query_variants(raw: &str) -> Vec<String> {
    let base_tr = key_tr(raw);
    let base_ascii = key_ascii(raw);
    let mut variants = Vec::with_capacity(8);

    let push_unique = |list: &mut Vec<String>, s: String| {
        if !s.is_empty() && !list.iter().any(|existing| existing == &s) {
            list.push(s);
        }
    };

    push_unique(&mut variants, base_tr.clone());

    // Common Azerbaijani / Karluk / ASCII <-> Modern Turkish stem equivalences
    match base_ascii.as_str() {
        "gozel" | "guzel" => push_unique(&mut variants, "güzel".to_string()),
        "mekteb" => push_unique(&mut variants, "mektep".to_string()),
        "kitab" => push_unique(&mut variants, "kitap".to_string()),
        "konul" | "kongul" | "gonul" => {
            push_unique(&mut variants, "gönül".to_string());
            push_unique(&mut variants, "köñül".to_string());
        }
        "tenri" | "tengri" | "tanri" => {
            push_unique(&mut variants, "teñri".to_string());
            push_unique(&mut variants, "tanrı".to_string());
        }
        "yahsi" | "yaksi" => {
            push_unique(&mut variants, "yaḫşı".to_string());
            push_unique(&mut variants, "yaxşı".to_string());
        }
        "turk" => push_unique(&mut variants, "türk".to_string()),
        "dag" => push_unique(&mut variants, "dağ".to_string()),
        "hos" => push_unique(&mut variants, "hoş".to_string()),
        "yagiz" => push_unique(&mut variants, "yağız".to_string()),
        "cagatay" => push_unique(&mut variants, "çağatay".to_string()),
        "kel" => push_unique(&mut variants, "gel".to_string()),
        "keldi" => push_unique(&mut variants, "geldi".to_string()),
        "kok" | "gok" => {
            push_unique(&mut variants, "gök".to_string());
            push_unique(&mut variants, "kök".to_string());
        }
        _ => {}
    }

    // Final voiced/voiceless stop alternation (Azerbaijani/Ottoman -b/-d/-c <-> TR -p/-t/-ç)
    if let Some(last) = base_tr.chars().last() {
        let stem = &base_tr[..base_tr.len() - last.len_utf8()];
        if !stem.is_empty() {
            let alt = match last {
                'b' => Some('p'),
                'p' => Some('b'),
                'd' => Some('t'),
                't' => Some('d'),
                'c' => Some('ç'),
                'ç' => Some('c'),
                _ => None,
            };
            if let Some(a) = alt {
                push_unique(&mut variants, format!("{stem}{a}"));
            }
        }
    }

    // Initial k/g alternation for Karluk/Oğuz roots (e.g. kel- <-> gel-, konul <-> gönül)
    if let Some(rest) = base_tr.strip_prefix('k') {
        if !rest.is_empty() {
            push_unique(&mut variants, format!("g{rest}"));
        }
    } else if let Some(rest) = base_tr.strip_prefix('g') {
        if !rest.is_empty() {
            push_unique(&mut variants, format!("k{rest}"));
        }
    }

    push_unique(&mut variants, base_ascii);
    variants
}

pub fn is_back_vowel(ch: char) -> bool {
    matches!(ch, 'a' | 'â' | 'ā' | 'ı' | 'o' | 'u' | 'û' | 'ū')
}

pub fn is_front_vowel(ch: char) -> bool {
    matches!(ch, 'e' | 'ė' | 'ä' | 'ə' | 'i' | 'î' | 'ī' | 'ö' | 'ü')
}

pub fn is_vowel(ch: char) -> bool {
    is_back_vowel(ch) || is_front_vowel(ch)
}

pub fn is_rounded_vowel(ch: char) -> bool {
    matches!(ch, 'o' | 'ö' | 'u' | 'ü' | 'û' | 'ū')
}

/// Returns `true` if the last vowel of `word` is a back vowel (`a, ı, o, u`).
pub fn is_back_harmonic(word: &str) -> bool {
    let lower = to_turkish_lower(word);
    for ch in lower.chars().rev() {
        if is_back_vowel(ch) {
            return true;
        }
        if is_front_vowel(ch) {
            return false;
        }
    }
    true
}

/// Returns `true` if the last vowel of `word` is rounded (`o, ö, u, ü`).
pub fn last_vowel_is_rounded(word: &str) -> bool {
    let lower = to_turkish_lower(word);
    for ch in lower.chars().rev() {
        if is_vowel(ch) {
            return is_rounded_vowel(ch);
        }
    }
    false
}

/// Returns `true` if `word` ends with a voiceless Turkish consonant (`f, s, t, k, ç, ş, h, p`).
pub fn ends_with_voiceless(word: &str) -> bool {
    let lower = to_turkish_lower(word);
    matches!(
        lower.chars().last(),
        Some('f' | 's' | 't' | 'k' | 'ḳ' | 'q' | 'ç' | 'ş' | 'h' | 'ḫ' | 'x' | 'p')
    )
}
