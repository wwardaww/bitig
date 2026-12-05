//! Ottoman Turkish (Osmanlı Türkçesi) candidate generator.
//!
//! Combines the 17,543-entry Ottoman lexicon with classical Kāmûs-ı Türkî
//! homograph disambiguation (`dağ -> طاغ (dağ) · داغ (yara/keder)`,
//! `gönül -> كوكل · گوڭل`, `hoş -> خوش`, `su -> صو`, `kitap -> كتاب`),
//! productive Oğuz suffix morphology (`-yor -> یور`, `-dır -> در`, `-da -> ده`,
//! `-dan -> دن`, `-lar/-ler -> لر`, `-ım/-im -> م`, `-dı/-di -> دی`),
//! and deterministic Ottoman orthographic fallback.

use crate::lexicon::bank;
use crate::normalize::{is_back_harmonic, key_ascii, key_tr, query_variants, to_turkish_lower};
use crate::Candidate;

/// Curated primary homograph disambiguations & high-frequency Oğuz stems
/// guaranteeing Kamus-ı Türki canonical ordering.
fn curated_ottoman(qa: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match qa {
        "dag" => &[
            ("طاغ", "dağ", "dağ (yüksek yeryüzü)"),
            ("داغ", "dâğ", "yara, keder, dağlama"),
        ],
        "hos" => &[("خوش", "hoş", "hoş, güzel, tatlı")],
        "su" => &[("صو", "su", "su, akarsu")],
        "gonul" | "konul" | "kongul" => &[
            ("كوكل", "göñül", "gönül, kalp (klasik)"),
            ("گوڭل", "göñül", "gönül (sağır kef ile)"),
        ],
        "kitap" | "kitab" => &[("كتاب", "kitâb", "kitap, eser")],
        "guzel" | "gozel" => &[("كوزل", "güzel", "güzel, hoş, latif")],
        "mektep" | "mekteb" => &[("مكتب", "mekteb", "mektep, okul")],
        "gel" => &[("كل", "gel", "gelmek (emir)")],
        "geldi" => &[("كلدی", "geldi", "gel- + -di")],
        "geliyor" => &[("كلیور", "geliyor", "gel- + -iyor")],
        "geliyorum" => &[("كلیورم", "geliyorum", "gel- + -iyor + -um")],
        "turk" => &[("ترك", "türk", "Türk")],
        "turkce" => &[("تركجه", "türkçe", "Türkçe")],
        "istanbul" => &[("استانبول", "İstanbul", "İstanbul")],
        "ankara" => &[("آنقره", "Ankara", "Ankara")],
        "da" => &[
            ("ده", "da", "da/de bağlacı"),
            ("دخی", "dahı", "dahi, bile"),
        ],
        "de" => &[
            ("ده", "de", "de/da bağlacı"),
            ("دخی", "dahı", "dahi, bile"),
        ],
        "ama" => &[
            ("اما", "ammâ", "ama, fakat, lakin"),
            ("اعمی", "a‘mâ", "kör, görme engelli"),
        ],
        "yoksa" => &[("یوقسه", "yoksa", "yoksa, aksi takdirde")],
        "sana" => &[
            ("سكا", "saña", "sana (klasik zamir)"),
            ("سڭا", "saña", "sana (sağır kef ile)"),
        ],
        "bana" => &[
            ("بكا", "baña", "bana (klasik zamir)"),
            ("بڭا", "baña", "bana (sağır kef ile)"),
        ],
        "ona" => &[
            ("اوكا", "oña", "ona (klasik zamir)"),
            ("اوڭا", "oña", "ona (sağır kef ile)"),
        ],
        _ => &[],
    }
}

/// Core Ottoman verb roots for instant Oğuz verbal suffix attachment.
fn ottoman_verb_stem(stem_ascii: &str) -> Option<(&'static str, &'static str, bool)> {
    // Returns (ottoman_arabic_stem, display_label, is_back)
    match stem_ascii {
        "gel" => Some(("كل", "gel-", false)),
        "git" | "gid" => Some(("كیت", "git-", false)),
        "ol" => Some(("اول", "ol-", true)),
        "et" | "ed" => Some(("ایت", "et-", false)),
        "yap" => Some(("یاپ", "yap-", true)),
        "yaz" => Some(("یاز", "yaz-", true)),
        "oku" => Some(("اوقو", "oku-", true)),
        "sev" => Some(("سو", "sev-", false)),
        "bil" => Some(("بیل", "bil-", false)),
        "gor" => Some(("كور", "gör-", false)),
        "ver" => Some(("ویر", "ver-", false)),
        "al" => Some(("آل", "al-", true)),
        "kal" => Some(("قال", "kal-", true)),
        "bak" => Some(("باق", "bak-", true)),
        "cik" => Some(("چیق", "çık-", true)),
        "gir" => Some(("كیر", "gir-", false)),
        "dur" => Some(("طور", "dur-", true)),
        "de" | "di" => Some(("دی", "de-", false)),
        "sor" => Some(("صور", "sor-", true)),
        "bul" => Some(("بول", "bul-", true)),
        _ => None,
    }
}

/// Deterministic Latin -> Ottoman Turkish Arabic-script fallback converter.
pub fn latin_to_ottoman_arabic(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains(' ') {
        return trimmed
            .split_whitespace()
            .map(latin_to_ottoman_arabic)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
    }

    let lower = to_turkish_lower(trimmed);
    let chars: Vec<char> = lower
        .chars()
        .filter(|c| !matches!(c, '-' | '+' | '\'' | '’' | 'ʿ'))
        .collect();
    if chars.is_empty() {
        return String::new();
    }

    let back = is_back_harmonic(&lower);
    let mut out = String::with_capacity(chars.len() * 3);

    for (i, &ch) in chars.iter().enumerate() {
        let is_first = i == 0;
        let is_last = i + 1 == chars.len();
        match ch {
            'a' | 'â' | 'ā' => {
                if is_first {
                    out.push('آ');
                } else {
                    out.push('ا');
                }
            }
            'e' | 'ä' | 'ə' | 'ė' => {
                if is_first {
                    out.push('ا');
                } else if is_last {
                    out.push('ه');
                }
                // Medial short /e/ is normally omitted in classical Ottoman rika/matbu
            }
            'ı' | 'i' | 'î' | 'ī' => {
                if is_first {
                    out.push_str("ای");
                } else {
                    out.push('ی');
                }
            }
            'o' | 'ö' | 'u' | 'û' | 'ū' | 'ü' => {
                if is_first {
                    out.push_str("او");
                } else {
                    out.push('و');
                }
            }
            'b' => out.push('ب'),
            'p' => out.push('پ'),
            't' => out.push(if back && is_first { 'ط' } else { 'ت' }),
            'c' => out.push('ج'),
            'ç' => out.push('چ'),
            'h' => out.push('ه'),
            'ḥ' => out.push('ح'),
            'ḫ' | 'x' => out.push('خ'),
            'd' => out.push('د'),
            'r' => out.push('ر'),
            'z' => out.push('ز'),
            'j' => out.push('ژ'),
            's' => out.push('س'),
            'ş' => out.push('ش'),
            'ğ' | 'ġ' => out.push('غ'),
            'f' => out.push('ف'),
            'q' | 'ḳ' => out.push('ق'),
            'k' => out.push(if back { 'ق' } else { 'ك' }),
            'g' => out.push('ك'),
            'ñ' | 'ŋ' => out.push('ڭ'),
            'l' => out.push('ل'),
            'm' => out.push('م'),
            'n' => out.push('ن'),
            'v' | 'w' => out.push('و'),
            'y' => out.push('ی'),
            c if ('\u{0600}'..='\u{06FF}').contains(&c) => out.push(c),
            _ => {}
        }
    }

    out
}

/// Productive Oğuz suffix attachment for inflected Ottoman words.
fn try_inflected_ottoman(input: &str) -> Option<(String, String, String)> {
    let qt = key_tr(input);
    let qa = key_ascii(input);
    if qt.chars().count() < 4 {
        return None;
    }

    // 1. Verb + progressive / past suffixes
    const VERB_SUFFIXES: &[(&str, &str, &str)] = &[
        ("iyorum", "یورم", "-iyor-um"),
        ("ıyorum", "یورم", "-ıyor-um"),
        ("uyorum", "یورم", "-uyor-um"),
        ("üyorum", "یورم", "-üyor-um"),
        ("iyorsun", "یورسڭ", "-iyor-sun"),
        ("ıyorsun", "یورسڭ", "-ıyor-sun"),
        ("iyoruz", "یورز", "-iyor-uz"),
        ("ıyoruz", "یورز", "-ıyor-uz"),
        ("iyorlar", "یورلر", "-iyor-lar"),
        ("ıyorlar", "یورلر", "-ıyor-lar"),
        ("iyor", "یور", "-iyor"),
        ("ıyor", "یور", "-ıyor"),
        ("uyor", "یور", "-uyor"),
        ("üyor", "یور", "-üyor"),
        ("yor", "یور", "-yor"),
        ("dim", "دم", "-dim"),
        ("dım", "دم", "-dım"),
        ("dum", "دم", "-dum"),
        ("düm", "دم", "-düm"),
        ("tim", "دم", "-tim"),
        ("tım", "دم", "-tım"),
        ("di", "دی", "-di"),
        ("dı", "دی", "-dı"),
        ("du", "دی", "-du"),
        ("dü", "دی", "-dü"),
        ("ti", "دی", "-ti"),
        ("tı", "دی", "-tı"),
        ("tu", "دی", "-tu"),
        ("tü", "دی", "-tü"),
        ("mek", "مك", "-mek"),
        ("mak", "مق", "-mak"),
    ];

    for &(suf, ota_suf, label_suf) in VERB_SUFFIXES {
        let suf_ascii = key_ascii(suf);
        if let Some(stem_a) = qa.strip_suffix(&suf_ascii) {
            if let Some((ota_stem, lbl, _)) = ottoman_verb_stem(stem_a) {
                return Some((
                    format!("{ota_stem}{ota_suf}"),
                    format!("{lbl}{label_suf}"),
                    "Osmanlıca fiil çekimi".to_string(),
                ));
            }
        }
    }

    // 2. Nominal suffixes on lexicon stems
    let lex = &bank().ottoman;
    // (tr_suffix, back_ota_suffix, front_ota_suffix, display_suffix)
    const NOUN_SUFFIXES: &[(&str, &str, &str, &str)] = &[
        ("lardan", "لردن", "لردن", "-lar-dan"),
        ("lerden", "لردن", "لردن", "-ler-den"),
        ("larda", "لرده", "لرده", "-lar-da"),
        ("lerde", "لرده", "لرده", "-ler-de"),
        ("larım", "لرم", "لرم", "-lar-ım"),
        ("lerim", "لرم", "لرم", "-ler-im"),
        ("lar", "لر", "لر", "-lar"),
        ("ler", "لر", "لر", "-ler"),
        ("dan", "دن", "دن", "-dan"),
        ("den", "دن", "دن", "-den"),
        ("tan", "دن", "دن", "-tan"),
        ("ten", "دن", "دن", "-ten"),
        ("dır", "در", "در", "-dır"),
        ("dir", "در", "در", "-dir"),
        ("dur", "در", "در", "-dur"),
        ("dür", "در", "در", "-dür"),
        ("tır", "در", "در", "-tır"),
        ("tir", "در", "در", "-tir"),
        ("lık", "لق", "لك", "-lık"),
        ("lik", "لق", "لك", "-lik"),
        ("luk", "لق", "لك", "-luk"),
        ("lük", "لق", "لك", "-lük"),
        ("sız", "سز", "سز", "-sız"),
        ("siz", "سز", "سز", "-siz"),
        ("suz", "سز", "سز", "-suz"),
        ("süz", "سز", "سز", "-süz"),
        ("da", "ده", "ده", "-da"),
        ("de", "ده", "ده", "-de"),
        ("ta", "ده", "ده", "-ta"),
        ("te", "ده", "ده", "-te"),
        ("ım", "م", "م", "-ım"),
        ("im", "م", "م", "-im"),
        ("um", "م", "م", "-um"),
        ("üm", "م", "م", "-üm"),
        ("ın", "ڭ", "ڭ", "-ın"),
        ("in", "ڭ", "ڭ", "-in"),
        ("un", "ڭ", "ڭ", "-un"),
        ("ün", "ڭ", "ڭ", "-ün"),
        ("lı", "لی", "لی", "-lı"),
        ("li", "لی", "لی", "-li"),
        ("lu", "لی", "لی", "-lu"),
        ("lü", "لی", "لی", "-lü"),
        ("cı", "جی", "جی", "-cı"),
        ("ci", "جی", "جی", "-ci"),
        ("cu", "جی", "جی", "-cu"),
        ("cü", "جی", "جی", "-cü"),
        ("çı", "جی", "جی", "-çı"),
        ("çi", "جی", "جی", "-çi"),
    ];

    for &(suf, back_ota, front_ota, disp_suf) in NOUN_SUFFIXES {
        let suf_a = key_ascii(suf);
        if let Some(stem_tr) = qt.strip_suffix(suf).or_else(|| qa.strip_suffix(&suf_a)) {
            if stem_tr.chars().count() < 2 {
                continue;
            }
            // Handle Turkish consonant softening in stem (kitab+ım -> kitap, gönl+üm -> gönül)
            let mut stem_candidates = query_variants(stem_tr);
            if stem_tr == "gönl" || stem_tr == "gonl" {
                stem_candidates.insert(0, "gönül".to_string());
            }
            for variant in stem_candidates {
                // Check curated first
                let va = key_ascii(&variant);
                if let Some(&(ota_stem, lbl, _)) = curated_ottoman(&va).first() {
                    let suf_script = if is_back_harmonic(&variant) {
                        back_ota
                    } else {
                        front_ota
                    };
                    return Some((
                        format!("{ota_stem}{suf_script}"),
                        format!("{lbl}{disp_suf}"),
                        "Osmanlıca ekli çekim".to_string(),
                    ));
                }
                let hits = lex.lookup_exact(&variant, 2);
                if let Some(hit) = hits.first() {
                    if !hit.entry.script.is_empty() && !hit.entry.headword.contains(' ') {
                        let suf_script = if is_back_harmonic(&hit.entry.headword) {
                            back_ota
                        } else {
                            front_ota
                        };
                        return Some((
                            format!("{}{}", hit.entry.script, suf_script),
                            format!("{}{}", hit.entry.headword, disp_suf),
                            short_gloss(&hit.entry.gloss),
                        ));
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

/// Generates ranked Ottoman Turkish IME candidates.
pub fn candidates_for(input: &str, max_candidates: usize) -> Vec<Candidate> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let lex = &bank().ottoman;
    let qa = key_ascii(trimmed);
    let mut out: Vec<Candidate> = Vec::with_capacity(max_candidates);

    let push_unique = |list: &mut Vec<Candidate>, text: String, label: String, note: String| {
        if text.is_empty() || list.len() >= max_candidates {
            return;
        }
        if !list.iter().any(|c| c.text == text) {
            list.push(Candidate { text, label, note });
        }
    };

    // 1. Curated classical Kāmûs-ı Türkî disambiguations first
    for &(script, label, note) in curated_ottoman(&qa) {
        push_unique(
            &mut out,
            script.to_string(),
            label.to_string(),
            note.to_string(),
        );
    }

    // 2. Exact lexicon matches across Turkish / Azerbaijani / ASCII variants
    let mut exact_hits = Vec::new();
    for variant in query_variants(trimmed) {
        for hit in lex.lookup_exact(&variant, 8) {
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

    for hit in exact_hits.iter().take(6) {
        if !hit.entry.script.is_empty() {
            push_unique(
                &mut out,
                hit.entry.script.clone(),
                hit.entry.headword.clone(),
                short_gloss(&hit.entry.gloss),
            );
        }
    }

    // 3. Productive Oğuz inflected forms
    let has_inflected = if let Some((text, label, note)) = try_inflected_ottoman(trimmed) {
        push_unique(&mut out, text, label, note);
        true
    } else {
        false
    };

    // 4. Ranking Contract: when there is NO curated, NO exact lexicon match, and NO
    // valid morphological match, candidate #1 MUST be the direct phonetic Ottoman form
    // (NEVER hijacked by a longer prefix completion like `logo -> لغوفت`).
    let has_exact_or_morph =
        !curated_ottoman(&qa).is_empty() || !exact_hits.is_empty() || has_inflected;
    if !has_exact_or_morph {
        let fallback = latin_to_ottoman_arabic(trimmed);
        if !fallback.is_empty() {
            push_unique(
                &mut out,
                fallback.clone(),
                trimmed.to_string(),
                "Osmanlıca fonetik yazım".to_string(),
            );
            // Offer Persian گ variant for modern/loanwords containing `g` (e.g. logo -> لوگو, github -> گیتهوب)
            if qa.contains('g') {
                let g_variant = fallback.replace('ك', "گ");
                if g_variant != fallback {
                    push_unique(
                        &mut out,
                        g_variant,
                        trimmed.to_string(),
                        "Osmanlıca (گ ile)".to_string(),
                    );
                }
            }
        }
    }

    // 5. Prefix completions ALWAYS appear at position #2 or lower (and only for len >= 3)
    if qa.len() >= 3 && out.len() < max_candidates {
        for hit in lex.lookup_prefix(trimmed, 6) {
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

    // Final safety fallback if somehow still empty
    if out.is_empty() {
        let fallback = latin_to_ottoman_arabic(trimmed);
        if !fallback.is_empty() {
            push_unique(
                &mut out,
                fallback,
                trimmed.to_string(),
                "Osmanlıca fonetik yazım".to_string(),
            );
        }
    }

    out
}
