//! Classical Chagatai Turkic (Çağatay Türkçesi / Karluk) candidate generator.
//!
//! Combines the 10,489-entry Chagatai lexicon with authentic Karluk orthography
//! (`yaxşı -> 1 یاخشی · 2 یخشی · 3 یاخشیلیق`, `gönül / gonul / konul -> 1 كوڭول`,
//! `geldi -> 1 كەلدی`), productive Karluk suffix attachment (`-lar/-ler`, `-da/-de`,
//! `-dın/-din`, `-ġa/-ge`, `-ım/-im`, `-ıñ/-iñ`, `-dı/-di`, `-dur/-dür`),
//! and deterministic Chagatai Arabic-Persian fallback conversion.

use crate::lexicon::bank;
use crate::normalize::{
    ends_with_voiceless, is_back_harmonic, key_ascii, key_tr, query_variants, to_turkish_lower,
};
use crate::Candidate;

/// Curated authentic Karluk / Classical Chagatai forms ensuring exact canonical
/// orthography for core high-frequency vocabulary and Azeri/TR/ASCII inputs.
fn curated_chagatai(qa: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match qa {
        "yahsi" | "yaksi" => &[
            ("یاخشی", "yaḫşı", "iyi, güzel (Karluk)"),
            ("یخشی", "yaḫşı", "iyi, güzel (klasik imlâ)"),
            ("یاخشیلیق", "yaḫşılıḳ", "iyilik, güzellik"),
        ],
        "gonul" | "konul" | "kongul" => &[
            ("كوڭول", "köñül", "gönül, kalp (Karluk)"),
            ("کونکول", "köñül", "gönül, kalp (sözlük)"),
        ],
        "geldi" | "keldi" => &[
            ("كەلدی", "keldi", "kel- + -di (geldi)"),
            ("کیلدی", "kėldi", "klasik yazılış"),
        ],
        "gel" | "kel" => &[
            ("كەل", "kel", "gel! (emir)"),
            ("کیل", "kėl", "gel! (klasik)"),
        ],
        "cagatay" => &[
            ("چاغاتای", "çaġatay", "Çağatay Türkçesi"),
            ("جغتای", "çaġatay", "tarihî yazılış"),
        ],
        "yagiz" => &[
            ("یاغیز", "yaġız", "yağız, esmer, koyu"),
        ],
        "gozel" => &[
            ("گوزەل", "gözel", "güzel, hoş"),
            ("یاخشی", "yaḫşı", "iyi, güzel"),
        ],
        "mekteb" | "mektep" => &[
            ("مەكتەب", "mekteb", "mektep, okul"),
            ("مكتب", "mekteb", "klasik imlâ"),
        ],
        "turk" => &[("تورك", "türk", "Türk")],
        "turkce" | "turki" => &[("توركی", "türkî", "Türkçe, Türkî")],
        "tenri" | "tanri" | "tengri" => &[
            ("تەڭری", "teñri", "Tanrı, Allah"),
            ("تنگری", "teñri", "klasik yazılış"),
        ],
        "kitap" | "kitab" => &[
            ("كتاب", "kitâb", "kitap"),
            ("بیتیك", "bitik", "kitap, mektup, yazı"),
        ],
        "de" => &[
            ("دە", "de", "de/da bağlacı"),
            ("داغی", "daġı", "dahi, yine"),
        ],
        "da" => &[
            ("دا", "da", "da/de bağlacı"),
            ("داغی", "daġı", "dahi, yine"),
        ],
        "unutma" => &[("اونوتما", "unutma", "unutma (olumsuz emir)")],
        "gibi" => &[
            ("کیبی", "kibi", "gibi (benzetme edatı)"),
            ("ینکلیغ", "yañlıġ", "gibi, benzer"),
        ],
        "ayrica" => &[("آیریجا", "ayrıca", "ayrıca, bundan başka")],
        "gerek" => &[
            ("كەرەك", "kerek", "gerek, lazım"),
            ("کیراک", "kėrek", "gerek (klasik imlâ)"),
        ],
        "ceviri" => &[("چەویری", "çeviri", "çeviri")],
        _ => &[],
    }
}

/// Core Karluk verbal roots (`gel -> kel`, `git -> ket`, `ver -> ber`, etc.).
fn chagatai_verb_stem(stem_ascii: &str) -> Option<(&'static str, &'static str, bool)> {
    // Returns (arabic_stem, latin_label, is_back)
    match stem_ascii {
        "gel" | "kel" => Some(("كەل", "kel-", false)),
        "git" | "gid" | "ket" => Some(("كەت", "ket-", false)),
        "ver" | "ber" => Some(("بەر", "ber-", false)),
        "ol" | "bol" => Some(("بول", "bol-", true)),
        "al" => Some(("آل", "al-", true)),
        "kal" | "qal" => Some(("قال", "ḳal-", true)),
        "yaz" | "bit" => Some(("یاز", "yaz-", true)),
        "oku" | "oqu" => Some(("اوقو", "oḳu-", true)),
        "bil" => Some(("بیل", "bil-", false)),
        "sev" | "soy" => Some(("سوی", "söy-", false)),
        "gor" | "kor" => Some(("كور", "kör-", false)),
        "de" | "di" => Some(("دە", "de-", false)),
        "et" | "ed" | "qil" | "kil" => Some(("قیل", "ḳıl-", true)),
        "dur" | "tur" => Some(("تور", "tur-", true)),
        "sor" | "sora" => Some(("سورا", "sora-", true)),
        "tap" | "bul" => Some(("تاپ", "tap-", true)),
        "unut" => Some(("اونوت", "unut-", true)),
        _ => None,
    }
}

/// Deterministic Latin -> Classical Chagatai Arabic-Persian converter.
pub fn latin_to_chagatai_arabic(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains(' ') {
        return trimmed
            .split_whitespace()
            .map(latin_to_chagatai_arabic)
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
    let has_front = chars
        .iter()
        .any(|&c| matches!(c, 'e' | 'ä' | 'ə' | 'i' | 'ö' | 'ü'));

    let mut out = String::with_capacity(chars.len() * 3);
    for (i, &ch) in chars.iter().enumerate() {
        let is_first = i == 0;
        match ch {
            'a' | 'â' | 'ā' => {
                if is_first {
                    out.push('آ');
                } else {
                    out.push('ا');
                }
            }
            'e' | 'ä' | 'ə' => {
                if is_first {
                    out.push_str("ئە");
                } else {
                    out.push('ە');
                }
            }
            'ė' | 'ı' | 'i' | 'î' | 'ī' => {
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
            't' => out.push('ت'),
            'c' => out.push('ج'),
            'ç' => out.push('چ'),
            'x' | 'ḫ' => out.push('خ'),
            'ḥ' => out.push('ح'),
            'h' => out.push('ه'),
            'd' => out.push('د'),
            'r' => out.push('ر'),
            'z' => out.push('ز'),
            'j' => out.push('ژ'),
            's' => out.push('س'),
            'ş' => out.push('ش'),
            'ġ' | 'ğ' => out.push('غ'),
            'ḳ' | 'q' => out.push('ق'),
            'k' => out.push(if back && !has_front { 'ق' } else { 'ك' }),
            'g' => out.push('گ'),
            'ñ' | 'ŋ' => out.push('ڭ'),
            'l' => out.push('ل'),
            'm' => out.push('م'),
            'n' => out.push('ن'),
            'f' => out.push('ف'),
            'v' | 'w' => out.push('و'),
            'y' => out.push('ی'),
            c if ('\u{0600}'..='\u{06FF}').contains(&c) => out.push(c),
            _ => {}
        }
    }

    out
}

/// Productive Karluk suffix attachment (`-lar/-ler`, `-da/-de`, `-dın/-din`,
/// `-ġa/-ge`, `-ım/-im`, `-ıñ/-iñ`, `-dı/-di`, `-dur/-dür`).
fn try_inflected_chagatai(input: &str) -> Option<(String, String, String)> {
    let qt = key_tr(input);
    let qa = key_ascii(input);
    if qt.chars().count() < 4 {
        return None;
    }

    // 1. Karluk verb + tense/copula endings
    const VERB_ENDINGS: &[(&str, &str, &str)] = &[
        ("dim", "دیم", "-dim"),
        ("dım", "دیم", "-dım"),
        ("dum", "دوم", "-dum"),
        ("düm", "دوم", "-düm"),
        ("tim", "تیم", "-tim"),
        ("tım", "تیم", "-tım"),
        ("di", "دی", "-di"),
        ("dı", "دی", "-dı"),
        ("du", "دی", "-du"),
        ("dü", "دی", "-dü"),
        ("ti", "تی", "-ti"),
        ("tı", "تی", "-tı"),
        ("dur", "دور", "-dur"),
        ("dür", "دور", "-dür"),
        ("dır", "دور", "-dur"),
        ("dir", "دور", "-dür"),
        ("mek", "مەك", "-mek"),
        ("mak", "ماق", "-maḳ"),
        ("ma", "ما", "-ma"),
        ("me", "مە", "-me"),
    ];

    for &(suf, chg_suf, label_suf) in VERB_ENDINGS {
        let suf_a = key_ascii(suf);
        if let Some(stem_a) = qa.strip_suffix(&suf_a) {
            if let Some((chg_stem, lbl, _)) = chagatai_verb_stem(stem_a) {
                return Some((
                    format!("{chg_stem}{chg_suf}"),
                    format!("{lbl}{label_suf}"),
                    "Çağatayca fiil çekimi".to_string(),
                ));
            }
        }
    }

    // 2. Karluk nominal suffixes on curated or lexicon stems
    let lex = &bank().chagatai;
    // (tr_suffix, back_chg, front_chg, back_voiceless, front_voiceless, karluk_label)
    const NOUN_SUFFIXES: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("lar", "لار", "لەر", "لار", "لەر", "-lar/-ler"),
        ("ler", "لار", "لەر", "لار", "لەر", "-lar/-ler"),
        ("dın", "دین", "دین", "تین", "تین", "-dın/-din"),
        ("din", "دین", "دین", "تین", "تین", "-dın/-din"),
        ("dan", "دین", "دین", "تین", "تین", "-dın/-din"),
        ("den", "دین", "دین", "تین", "تین", "-dın/-din"),
        ("tan", "تین", "تین", "تین", "تین", "-tın/-tin"),
        ("ten", "تین", "تین", "تین", "تین", "-tın/-tin"),
        ("dur", "دور", "دور", "تور", "تور", "-dur/-dür"),
        ("dür", "دور", "دور", "تور", "تور", "-dur/-dür"),
        ("dır", "دور", "دور", "تور", "تور", "-dur/-dür"),
        ("dir", "دور", "دور", "تور", "تور", "-dur/-dür"),
        ("lık", "لیق", "لیك", "لیق", "لیك", "-lıḳ/-lik"),
        ("lik", "لیق", "لیك", "لیق", "لیك", "-lıḳ/-lik"),
        ("lıq", "لیق", "لیك", "لیق", "لیك", "-lıḳ/-lik"),
        ("da", "دا", "دە", "تا", "تە", "-da/-de"),
        ("de", "دا", "دە", "تا", "تە", "-da/-de"),
        ("ta", "تا", "تە", "تا", "تە", "-ta/-te"),
        ("te", "تا", "تە", "تا", "تە", "-ta/-te"),
        ("ğa", "غا", "گە", "قا", "كە", "-ġa/-ge"),
        ("ga", "غا", "گە", "قا", "كە", "-ġa/-ge"),
        ("ge", "غا", "گە", "قا", "كە", "-ġa/-ge"),
        ("ka", "قا", "كە", "قا", "كە", "-ḳa/-ke"),
        ("ke", "قا", "كە", "قا", "كە", "-ḳa/-ke"),
        ("ım", "یم", "یم", "یم", "یم", "-ım/-im"),
        ("im", "یم", "یم", "یم", "یم", "-ım/-im"),
        ("um", "وم", "وم", "وم", "وم", "-um/-üm"),
        ("üm", "وم", "وم", "وم", "وم", "-um/-üm"),
        ("ın", "یڭ", "یڭ", "یڭ", "یڭ", "-ıñ/-iñ"),
        ("in", "یڭ", "یڭ", "یڭ", "یڭ", "-ıñ/-iñ"),
        ("un", "وڭ", "وڭ", "وڭ", "وڭ", "-uñ/-üñ"),
        ("ün", "وڭ", "وڭ", "وڭ", "وڭ", "-uñ/-üñ"),
        ("ca", "جا", "جە", "چا", "چە", "-ca/-ce"),
        ("ce", "جا", "جە", "چا", "چە", "-ca/-ce"),
        ("ça", "چا", "چە", "چا", "چە", "-ça/-çe"),
        ("çe", "چا", "چە", "چا", "چە", "-ça/-çe"),
        ("a", "غا", "گە", "قا", "كە", "-ġa/-ge"),
        ("e", "غا", "گە", "قا", "كە", "-ġa/-ge"),
    ];

    for &(suf, b_v, f_v, b_vl, f_vl, label_suf) in NOUN_SUFFIXES {
        let suf_a = key_ascii(suf);
        // Never mis-strip bare 1-letter `-a`/`-e` from `-ca/-ce/-ça/-çe/-ma/-me` words
        if suf.len() == 1
            && (qt.ends_with("ca")
                || qt.ends_with("ce")
                || qt.ends_with("ça")
                || qt.ends_with("çe")
                || qt.ends_with("ma")
                || qt.ends_with("me"))
        {
            continue;
        }
        if let Some(stem_tr) = qt.strip_suffix(suf).or_else(|| qa.strip_suffix(&suf_a)) {
            let min_stem = if suf.len() == 1 { 3 } else { 2 };
            if stem_tr.chars().count() < min_stem {
                continue;
            }
            let mut stem_candidates = if suf.len() == 1 {
                // Require exact stem for bare `-a`/`-e` to avoid false dative splits
                vec![stem_tr.to_string()]
            } else {
                query_variants(stem_tr)
            };
            if stem_tr == "gönl" || stem_tr == "gonl" {
                stem_candidates.insert(0, "gönül".to_string());
            }

            for variant in stem_candidates {
                let va = key_ascii(&variant);
                let back = is_back_harmonic(&variant);
                let voiceless = ends_with_voiceless(&variant);
                let chosen_suf = match (back, voiceless) {
                    (true, false) => b_v,
                    (false, false) => f_v,
                    (true, true) => b_vl,
                    (false, true) => f_vl,
                };

                if let Some(&(chg_stem, lbl, _)) = curated_chagatai(&va).first() {
                    return Some((
                        format!("{chg_stem}{chosen_suf}"),
                        format!("{lbl}{label_suf}"),
                        "Çağatayca ekli çekim".to_string(),
                    ));
                }

                let hits = lex.lookup_exact(&variant, 2);
                if let Some(hit) = hits.first() {
                    if !hit.entry.headword.contains(' ') {
                        let stem_script = if hit.entry.script.is_empty() {
                            latin_to_chagatai_arabic(&hit.entry.headword)
                        } else {
                            hit.entry.script.clone()
                        };
                        return Some((
                            format!("{stem_script}{chosen_suf}"),
                            format!("{}{}", hit.entry.headword, label_suf),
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

/// Generates ranked Classical Chagatai IME candidates.
pub fn candidates_for(input: &str, max_candidates: usize) -> Vec<Candidate> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let lex = &bank().chagatai;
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

    // 1. Curated authentic Karluk forms first
    for &(script, label, note) in curated_chagatai(&qa) {
        push_unique(
            &mut out,
            script.to_string(),
            label.to_string(),
            note.to_string(),
        );
    }

    // 2. Exact matches from the 10,489-entry Chagatai lexicon
    let mut exact_hits = Vec::new();
    for variant in query_variants(trimmed) {
        for hit in lex.lookup_exact(&variant, 8) {
            if !exact_hits
                .iter()
                .any(|existing: &crate::lexicon::LexHit<'_>| {
                    existing.entry.headword == hit.entry.headword
                        && existing.entry.script == hit.entry.script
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
        let script = if hit.entry.script.is_empty() {
            latin_to_chagatai_arabic(&hit.entry.headword)
        } else {
            hit.entry.script.clone()
        };
        push_unique(
            &mut out,
            script,
            hit.entry.headword.clone(),
            short_gloss(&hit.entry.gloss),
        );
    }

    // 3. Productive Karluk suffix inflection
    let has_inflected = if let Some((text, label, note)) = try_inflected_chagatai(trimmed) {
        push_unique(&mut out, text, label, note);
        true
    } else {
        false
    };

    // 4. Ranking Contract: when there is NO curated, NO exact lexicon match, and NO
    // valid morphological match, candidate #1 MUST be the direct phonetic Chagatai form
    // (NEVER hijacked by longer prefix completions like `ha -> ایل` or `çeviri -> آیلانماق`).
    let has_exact_or_morph =
        !curated_chagatai(&qa).is_empty() || !exact_hits.is_empty() || has_inflected;
    if !has_exact_or_morph {
        let fallback = latin_to_chagatai_arabic(trimmed);
        if !fallback.is_empty() {
            push_unique(
                &mut out,
                fallback,
                trimmed.to_string(),
                "Çağatayca fonetik yazım".to_string(),
            );
        }
    }

    // 5. Prefix completions ALWAYS appear at position #2 or lower (and only for len >= 3)
    if qa.len() >= 3 && out.len() < max_candidates {
        for hit in lex.lookup_prefix(trimmed, 6) {
            let script = if hit.entry.script.is_empty() {
                latin_to_chagatai_arabic(&hit.entry.headword)
            } else {
                hit.entry.script.clone()
            };
            push_unique(
                &mut out,
                script,
                hit.entry.headword.clone(),
                short_gloss(&hit.entry.gloss),
            );
        }
    }

    // Final safety fallback if somehow still empty
    if out.is_empty() {
        let fallback = latin_to_chagatai_arabic(trimmed);
        if !fallback.is_empty() {
            push_unique(
                &mut out,
                fallback,
                trimmed.to_string(),
                "Çağatayca fonetik yazım".to_string(),
            );
        }
    }

    out
}
