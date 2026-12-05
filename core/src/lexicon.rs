//! Embedded compact lexicons (29,722 total entries across Chagatai, Ottoman Turkish,
//! and Old Turkic) loaded once via `OnceLock` with sub-millisecond O(1) exact and
//! O(log N) prefix search.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::normalize::{key_ascii, key_tr};

const CHG_JSON: &str = include_str!("../../data/lexicon-tr-chg.min.json");
const OTA_JSON: &str = include_str!("../../data/lexicon-tr-ota.min.json");
const OTK_JSON: &str = include_str!("../../data/lexicon-tr-otk.min.json");

#[derive(Debug, Deserialize)]
struct RawLexicon {
    #[allow(dead_code)]
    v: u32,
    #[allow(dead_code)]
    s: Vec<String>,
    e: Vec<(String, String, String, String, u32)>,
    i: HashMap<String, Vec<usize>>,
}

#[derive(Debug, Clone)]
pub struct LexEntry {
    pub headword: String,
    pub script: String,
    pub pos: String,
    pub gloss: String,
    pub source_mask: u32,
    pub hw_tr: String,
    pub hw_ascii: String,
}

#[derive(Debug, Clone)]
pub struct LexHit<'a> {
    pub entry: &'a LexEntry,
    pub score: i32,
}

pub struct Lexicon {
    pub entries: Vec<LexEntry>,
    /// Keyed by `key_tr` -> list of `(entry_idx, index_priority_bonus)`.
    by_tr: HashMap<String, Vec<(usize, i32)>>,
    /// Keyed by `key_ascii` -> list of `(entry_idx, index_priority_bonus)`.
    by_ascii: HashMap<String, Vec<(usize, i32)>>,
    /// Sorted unique ASCII keys for O(log N) prefix completion.
    sorted_ascii: Vec<(String, Vec<(usize, i32)>)>,
}

impl Lexicon {
    fn from_json(raw_json: &str, sanitize_otk: bool) -> Self {
        let parsed: RawLexicon = match serde_json::from_str(raw_json) {
            Ok(v) => v,
            Err(_) => {
                return Self {
                    entries: Vec::new(),
                    by_tr: HashMap::new(),
                    by_ascii: HashMap::new(),
                    sorted_ascii: Vec::new(),
                };
            }
        };

        let mut entries = Vec::with_capacity(parsed.e.len());
        for (headword, mut script, pos, gloss, source_mask) in parsed.e {
            if sanitize_otk && script.contains('\u{10C30}') {
                // Defensive guard: never allow U+10C30 (ORKHON OP) in Old Turkic output.
                script = script.replace('\u{10C30}', "\u{10C1C}");
            }
            let hw_tr = key_tr(&headword);
            let hw_ascii = key_ascii(&headword);
            entries.push(LexEntry {
                headword,
                script,
                pos,
                gloss,
                source_mask,
                hw_tr,
                hw_ascii,
            });
        }

        let mut by_tr: HashMap<String, Vec<(usize, i32)>> =
            HashMap::with_capacity(parsed.i.len() + entries.len());
        let mut by_ascii: HashMap<String, Vec<(usize, i32)>> =
            HashMap::with_capacity(parsed.i.len() + entries.len());

        let insert_idx = |map: &mut HashMap<String, Vec<(usize, i32)>>,
                          key: String,
                          idx: usize,
                          bonus: i32| {
            if key.is_empty() {
                return;
            }
            let bucket = map.entry(key).or_default();
            if let Some(slot) = bucket.iter_mut().find(|(existing, _)| *existing == idx) {
                if bonus > slot.1 {
                    slot.1 = bonus;
                }
            } else {
                bucket.push((idx, bonus));
            }
        };

        // 1. Index modern Turkish reverse index (`i`) preserving curated order bonus.
        for (raw_key, idxs) in parsed.i {
            let kt = key_tr(&raw_key);
            let ka = key_ascii(&raw_key);
            for (pos, idx) in idxs.into_iter().enumerate() {
                if idx >= entries.len() {
                    continue;
                }
                let order_bonus = 240_i32.saturating_sub((pos as i32) * 28).max(0);
                insert_idx(&mut by_tr, kt.clone(), idx, order_bonus);
                insert_idx(&mut by_ascii, ka.clone(), idx, order_bonus);
            }
        }

        // 2. Index every entry's own classical headword (`e[idx].0`) with high bonus.
        for (idx, entry) in entries.iter().enumerate() {
            if !entry.hw_tr.is_empty() {
                insert_idx(&mut by_tr, entry.hw_tr.clone(), idx, 320);
            }
            if !entry.hw_ascii.is_empty() {
                insert_idx(&mut by_ascii, entry.hw_ascii.clone(), idx, 260);
            }
        }

        // 3. Build sorted ASCII prefix index for instant completions.
        let mut sorted_ascii: Vec<(String, Vec<(usize, i32)>)> =
            by_ascii.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        sorted_ascii.sort_unstable_by(|a, b| a.0.cmp(&b.0));

        Self {
            entries,
            by_tr,
            by_ascii,
            sorted_ascii,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Exact lookup across Turkish-normalized and ASCII-folded keys, returning ranked hits.
    pub fn lookup_exact(&self, query: &str, max_hits: usize) -> Vec<LexHit<'_>> {
        let qt = key_tr(query);
        let qa = key_ascii(query);
        if qt.is_empty() && qa.is_empty() {
            return Vec::new();
        }

        let mut scored: HashMap<usize, i32> = HashMap::new();

        if let Some(bucket) = self.by_tr.get(&qt) {
            for &(idx, bonus) in bucket {
                let s = self.score_entry(&self.entries[idx], &qt, &qa, bonus + 180);
                scored
                    .entry(idx)
                    .and_modify(|cur| *cur = (*cur).max(s))
                    .or_insert(s);
            }
        }

        if let Some(bucket) = self.by_ascii.get(&qa) {
            for &(idx, bonus) in bucket {
                let s = self.score_entry(&self.entries[idx], &qt, &qa, bonus);
                scored
                    .entry(idx)
                    .and_modify(|cur| *cur = (*cur).max(s))
                    .or_insert(s);
            }
        }

        let mut hits: Vec<LexHit<'_>> = scored
            .into_iter()
            .map(|(idx, score)| LexHit {
                entry: &self.entries[idx],
                score,
            })
            .collect();

        hits.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.entry.source_mask.cmp(&a.entry.source_mask))
                .then_with(|| a.entry.headword.len().cmp(&b.entry.headword.len()))
        });
        hits.truncate(max_hits);
        hits
    }

    /// O(log N) prefix completion lookup on ASCII-folded keys.
    /// Suppressed for short inputs (`len <= 2`) so 1–2 char inputs never pull in
    /// unrelated longer lexicon words or glosses.
    pub fn lookup_prefix(&self, query: &str, max_hits: usize) -> Vec<LexHit<'_>> {
        let qa = key_ascii(query);
        let qt = key_tr(query);
        if qa.len() < 3 {
            return Vec::new();
        }

        let start = self.sorted_ascii.partition_point(|(k, _)| k.as_str() < qa.as_str());
        let mut scored: HashMap<usize, i32> = HashMap::new();

        for (k, bucket) in self.sorted_ascii[start..].iter().take(48) {
            if !k.starts_with(&qa) {
                break;
            }
            if k == &qa {
                continue; // exact handled separately
            }
            // Prefer shorter completions close to typed prefix
            let extra_len = k.len().saturating_sub(qa.len()) as i32;
            let len_penalty = extra_len * 22;

            for &(idx, bonus) in bucket.iter().take(4) {
                let entry = &self.entries[idx];
                // Skip multi-word phrases in prefix completions unless user typed a space
                if !qa.contains(' ') && entry.headword.contains(' ') {
                    continue;
                }
                let base = self.score_entry(entry, &qt, &qa, bonus) - 350 - len_penalty;
                scored
                    .entry(idx)
                    .and_modify(|cur| *cur = (*cur).max(base))
                    .or_insert(base);
            }
        }

        let mut hits: Vec<LexHit<'_>> = scored
            .into_iter()
            .map(|(idx, score)| LexHit {
                entry: &self.entries[idx],
                score,
            })
            .collect();

        hits.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| a.entry.headword.len().cmp(&b.entry.headword.len()))
        });
        hits.truncate(max_hits);
        hits
    }

    fn score_entry(&self, entry: &LexEntry, qt: &str, qa: &str, base_bonus: i32) -> i32 {
        let mut score = base_bonus;

        if !entry.script.is_empty() {
            score += 480;
        }

        // Source mask attestation weight (count_ones + magnitude)
        score += (entry.source_mask.count_ones() as i32) * 260;
        score += (entry.source_mask.min(220) as i32) * 3;

        // Headword match bonus (Tier 1: exact headword always beats inverted-index gloss)
        if entry.hw_tr == qt {
            score += 900;
        } else if entry.hw_ascii == qa {
            score += 720;
        }

        // First gloss term match bonus (Tier 2: inverted-index gloss disambiguation)
        if let Some(first_gloss) = entry.gloss.split(',').next() {
            let gt = key_tr(first_gloss);
            let ga = key_ascii(first_gloss);
            if gt == qt {
                score += 480;
            } else if ga == qa {
                score += 380;
            }
        }

        // Single-word preference when query is single-word
        if !qt.contains(' ') && entry.headword.contains(' ') {
            score -= 420;
        }

        // Slight preference for canonical content & function POS tags over unknown POS
        if matches!(entry.pos.as_str(), "n" | "a" | "v" | "e" | "b") {
            score += 30;
        }

        score
    }
}

pub struct LexiconBank {
    pub chagatai: Lexicon,
    pub ottoman: Lexicon,
    pub gokturk: Lexicon,
}

static BANK: OnceLock<LexiconBank> = OnceLock::new();

/// Returns a reference to the globally initialized lexicon bank (loaded once in RAM).
pub fn bank() -> &'static LexiconBank {
    BANK.get_or_init(|| LexiconBank {
        chagatai: Lexicon::from_json(CHG_JSON, false),
        ottoman: Lexicon::from_json(OTA_JSON, false),
        gokturk: Lexicon::from_json(OTK_JSON, true),
    })
}
