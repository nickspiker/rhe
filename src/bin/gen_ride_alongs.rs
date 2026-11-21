//! Finds free morphological ride-alongs: relatives of an auto-assigned brief word (call → called, turn → turns/turned/turning) that can ride on the harder fingers of that brief's own chord at zero slot cost.
//!
//! Reads `src/layout/en/briefs.rs` (the auto-assigned briefs), `data/en_freq.txt`, and the words already claimed in `src/layout/en/ordered_briefs.rs`.
//! Prints Rust snippets to stdout: the ordered entries for `ordered_briefs.rs`, then the matching `ORDERED_CLAIMED` lines for `gen_briefs.rs`.
//! Paste them in by hand; the committed "Free morphological ride-alongs" sections in both files came from this output, curated (a set judged not morphological is replaced by a "no ride-alongs" comment).
//! Run after `gen_briefs` reassigns briefs to see which new ride-alongs opened up.
//!
//! Run with: `cargo run --release --bin gen_ride_alongs [ROOT]` (ROOT defaults to this crate).

use std::fs;
use std::path::{Path, PathBuf};

/// A relative must be at least this common to ride along.
const MIN_FREQ: u64 = 5000;

/// One finger of a chord. `difficulty` orders the fingers easiest → hardest: thumb < pinky < index < middle < ring.
#[derive(Clone, Copy)]
struct Finger {
    name: &'static str,
    difficulty: u8,
}

const R_THUMB: Finger = Finger { name: "R_THUMB", difficulty: 0 };
const R_PINKY: Finger = Finger { name: "R_PINKY", difficulty: 1 };
const L_PINKY: Finger = Finger { name: "L_PINKY", difficulty: 1 };
const R_IDX: Finger = Finger { name: "R_IDX", difficulty: 2 };
const L_IDX: Finger = Finger { name: "L_IDX", difficulty: 2 };
const R_MID: Finger = Finger { name: "R_MID", difficulty: 3 };
const L_MID: Finger = Finger { name: "L_MID", difficulty: 3 };
const R_RING: Finger = Finger { name: "R_RING", difficulty: 4 };
const L_RING: Finger = Finger { name: "L_RING", difficulty: 4 };

/// Pairs (brief word, candidate) that look like suffix relationships but are not morphological.
const FALSE_PAIRS: &[(&str, &str)] = &[
    ("as", "ass"), ("us", "using"), ("has", "ha"), ("off", "offer"),
    ("better", "bet"), ("bet", "better"), ("beautiful", "beauty"),
    ("beauty", "beautiful"), ("letter", "let"), ("let", "letter"),
    ("matter", "mat"), ("mat", "matter"), ("sounds", "so"),
    ("so", "sow"), ("so", "sos"), ("so", "sol"),
    ("or", "ore"), ("ore", "or"), ("an", "ans"),
    ("fire", "fir"), ("fir", "fire"),
    ("dinner", "din"), ("din", "dinner"),
    ("manner", "man"), ("man", "manner"),
    ("wonder", "wonderful"), ("wonderful", "wonder"), // not suffix: wonder+ful but wonder is not a suffix-stripped form of wonderful
    ("apartment", "apart"), // apart is not apartment-ment
    ("business", "busy"),   // not a suffix relationship
    ("certainly", "cert"),
    ("gone", "go"), // gone is irregular, not go+ne
    ("done", "do"), // irregular
    ("been", "be"), // irregular
    ("came", "cam"),
    ("said", "sa"),
    ("left", "lef"),
    ("course", "cours"),
    ("moment", "mo"),
    ("front", "fro"),
    ("morning", "morn"),     // morn is archaic
    ("afternoon", "after"),  // not morphological
    ("honey", "hone"),       // different words
    ("money", "mone"),
    ("story", "stor"),
    ("funny", "fun"),        // not fun+ny morphologically (or is it?)
    ("country", "count"),    // not count+ry
    ("sorry", "sor"),
    ("hospital", "hospit"),
    ("ago", "ag"),
    ("pretty", "pret"),
    ("yesterday", "yes"),
    ("everybody", "every"),
    ("together", "to"),
    ("control", "con"),
    ("continue", "contin"),
    ("continues", "contin"),
    ("security", "secur"),
    ("police", "polic"),
    ("system", "syst"),
    ("general", "genera"),
    ("ahead", "ah"),
    ("appreciate", "appreci"),
    ("imagine", "imagin"),
    ("return", "ret"),
    ("secret", "secr"),
    ("responsible", "respons"),
    ("responsibility", "respons"),
    ("accident", "accid"),
    ("experience", "experi"),
    ("detective", "detect"),
    ("information", "inform"),
    ("congratulations", "congratul"),
    ("relationship", "relat"),
    ("absolutely", "absolut"),
    ("immediately", "immedi"),
    ("impossible", "impossibl"),
    ("christmas", "christ"),
    ("difficult", "diffic"),
    ("attention", "attent"),
    ("department", "depart"),
    ("evidence", "evid"),
    ("terrible", "terr"),
    ("situation", "situat"),
    ("welcome", "welcom"),
    // Not suffix relationships
    ("this", "thy"),        // th+is ≠ th+y
    ("ever", "eve"),        // eve+r is not -er suffix
    ("should", "shoulder"), // not should+er
    ("with", "wit"),        // not wit+h
    ("even", "eve"),        // not eve+n
    ("enough", "enou"),
    ("number", "numb"),     // not numb+er
    ("numb", "number"),
    ("remember", "rememb"),
    ("doctor", "doct"),
    ("door", "do"),
    ("bit", "bite"),        // not bit = bite - e
    ("might", "mite"),
    ("end", "en"),
    ("her", "here"),        // not here - e
    ("run", "rune"),
    ("rest", "reste"),
    ("sit", "site"),        // not site - e
    ("site", "sit"),
    ("mean", "mea"),
    ("plan", "plane"),      // not plane - e (different words)
    ("plane", "plan"),
    ("fine", "fin"),        // not fin+e
    ("fin", "fine"),
    ("cal", "call"),        // not call-l  (cal is not a real suffix strip)
    ("called", "cal"),
    ("call", "cal"),
    ("person", "pers"),
    ("bet", "bets"),        // bet is not a morphological base of better
    ("age", "aged"),        // if age is not briefed, skip
    ("star", "start"),      // not star+t
    ("start", "star"),
    ("water", "wate"),
    ("under", "und"),
    ("figure", "fig"),
    ("figure", "figur"),
    ("cover", "cove"),
    ("matter", "matt"),     // matt is a name
    ("car", "cared"), ("car", "caring"), // cared/caring are from "care"
    ("me", "meal"), ("me", "ming"),      // not morphological
    ("alive", "al"),        // al is not alive-ive
    ("we", "wing"),         // not we+ing
    ("yes", "ye"),          // not y+es
    ("more", "moral"),      // not more+al
    ("thing", "th"),        // not morphological
    ("calling", "cal"),     // cal is a name
    ("was", "wa"),          // not morphological
    ("fine", "final"),      // not fine+al
    ("bit", "bitter"),      // not bit+ter
    ("home", "homer"),      // homer is a proper noun
    ("scared", "scar"),     // different meaning
    ("relationship", "relate"),
    ("out", "outing"),      // not a useful suffix
    ("young", "you"),       // not you+ng
    ("different", "differ"), // too distant
    ("interested", "inter"),
    ("interesting", "inter"),
    ("we", "weed"),         // not we+ed
];

const SUFFIXES: &[&str] = &[
    "s", "ed", "ing", "ly", "er", "tion", "al", "ment", "ness", "able", "ive", "ful", "ous", "ity",
];

/// Word → corpus count, sorted by word for binary search.
struct Freqs(Vec<(String, u64)>);

impl Freqs {
    fn get(&self, word: &str) -> u64 {
        match self.0.binary_search_by(|(w, _)| w.as_str().cmp(word)) {
            Ok(i) => self.0[i].1,
            Err(_) => 0,
        }
    }

    fn contains(&self, word: &str) -> bool {
        self.0.binary_search_by(|(w, _)| w.as_str().cmp(word)).is_ok()
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Length in bytes of the run of word characters at the start of `s`.
fn word_len(s: &str) -> usize {
    s.char_indices().find(|&(_, c)| !is_word_char(c)).map_or(s.len(), |(i, _)| i)
}

fn digit_len(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}

fn ws_len(s: &str) -> usize {
    s.char_indices().find(|&(_, c)| !c.is_whitespace()).map_or(s.len(), |(i, _)| i)
}

/// Matches `(0b<digits>,<ws>0b<digits>,<ws>"<word>")` at the start of `s`; returns (left, right, word, bytes consumed).
fn match_brief(s: &str) -> Option<(u32, u32, &str, usize)> {
    let mut at = 0;
    let take = |lit: &str, at: &mut usize| -> bool {
        if s[*at..].starts_with(lit) {
            *at += lit.len();
            true
        } else {
            false
        }
    };
    let bits = |digits: &str| u32::from_str_radix(digits, 2).unwrap_or_else(|_| panic!("briefs.rs: {digits:?} is not binary"));
    if !take("(0b", &mut at) {
        return None;
    }
    let n = digit_len(&s[at..]);
    if n == 0 {
        return None;
    }
    let left = &s[at..at + n];
    at += n;
    if !take(",", &mut at) {
        return None;
    }
    at += ws_len(&s[at..]);
    if !take("0b", &mut at) {
        return None;
    }
    let n = digit_len(&s[at..]);
    if n == 0 {
        return None;
    }
    let right = &s[at..at + n];
    at += n;
    if !take(",", &mut at) {
        return None;
    }
    at += ws_len(&s[at..]);
    if !take("\"", &mut at) {
        return None;
    }
    let n = word_len(&s[at..]);
    if n == 0 {
        return None;
    }
    let word = &s[at..at + n];
    at += n;
    if !take("\")", &mut at) {
        return None;
    }
    Some((bits(left), bits(right), word, at))
}

/// Every `(left, right, "word")` in briefs.rs, in first-seen order; a word listed twice keeps its first position and its last chord.
fn parse_briefs(root: &Path) -> Vec<(String, u32, u32)> {
    let text = fs::read_to_string(root.join("src/layout/en/briefs.rs")).expect("cannot read briefs.rs");
    let mut briefs: Vec<(String, u32, u32)> = Vec::new();
    let mut rest = text.as_str();
    while let Some(open) = rest.find("(0b") {
        rest = &rest[open..];
        match match_brief(rest) {
            Some((left, right, word, used)) => {
                match briefs.iter_mut().find(|(w, _, _)| w == word) {
                    Some(entry) => (entry.1, entry.2) = (left, right),
                    None => briefs.push((word.to_string(), left, right)),
                }
                rest = &rest[used..];
            }
            None => rest = &rest[1..],
        }
    }
    briefs
}

/// en_freq.txt: `word count` per line; any line not exactly two fields is skipped, and a repeated word keeps its last count.
fn parse_freqs(root: &Path) -> Freqs {
    let text = fs::read_to_string(root.join("data/en_freq.txt")).expect("cannot read en_freq.txt");
    let mut freqs: Vec<(String, u64)> = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(word), Some(count), None) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let count: u64 = count.parse().unwrap_or_else(|_| panic!("en_freq.txt: bad count {count:?} for {word:?}"));
        freqs.push((word.to_string(), count));
    }
    // Stable sort keeps file order within a word, so the last entry of each run is the last one in the file.
    freqs.sort_by(|a, b| a.0.cmp(&b.0));
    let mut dedup: Vec<(String, u64)> = Vec::with_capacity(freqs.len());
    for (w, c) in freqs {
        match dedup.last_mut() {
            Some(last) if last.0 == w => last.1 = c,
            _ => dedup.push((w, c)),
        }
    }
    Freqs(dedup)
}

/// Every `"word"` quoted anywhere in ordered_briefs.rs, sorted for binary search.
fn parse_ordered_claimed(root: &Path) -> Vec<String> {
    let text = fs::read_to_string(root.join("src/layout/en/ordered_briefs.rs")).expect("cannot read ordered_briefs.rs");
    let mut claimed: Vec<String> = Vec::new();
    let mut rest = text.as_str();
    while let Some(q) = rest.find('"') {
        rest = &rest[q + 1..];
        let n = word_len(rest);
        if n > 0 && rest[n..].starts_with('"') {
            claimed.push(rest[..n].to_string());
            rest = &rest[n + 1..];
        }
    }
    claimed.sort();
    claimed.dedup();
    claimed
}

fn has(sorted: &[String], word: &str) -> bool {
    sorted.binary_search_by(|w| w.as_str().cmp(word)).is_ok()
}

/// The fingers of a chord, easiest first (stable: ties keep right hand before left, then pinky/index/middle/ring order).
fn chord_fingers(left: u32, right: u32) -> Vec<Finger> {
    let mut fingers = Vec::new();
    for (hand, bit, f) in [
        (right, 0b10000, R_THUMB),
        (right, 0b01000, R_PINKY),
        (right, 0b00001, R_IDX),
        (right, 0b00010, R_MID),
        (right, 0b00100, R_RING),
        (left, 0b1000, L_PINKY),
        (left, 0b0001, L_IDX),
        (left, 0b0010, L_MID),
        (left, 0b0100, L_RING),
    ] {
        if hand & bit != 0 {
            fingers.push(f);
        }
    }
    fingers.sort_by_key(|f| f.difficulty);
    fingers
}

fn is_vowel(c: u8) -> bool {
    b"aeiou".contains(&c)
}

/// Candidate words formed by adding `suf` to `word`.
fn candidates_forward(word: &str, suf: &str) -> Vec<String> {
    let w = word.as_bytes();
    let s0 = suf.as_bytes()[0];
    let mut out = vec![format!("{word}{suf}")];
    // Drop final e before a vowel-initial suffix.
    if word.ends_with('e') && is_vowel(s0) {
        out.push(format!("{}{suf}", &word[..word.len() - 1]));
    }
    // Double the final consonant (CVC pattern).
    let n = w.len();
    if n >= 3 && b"bdgklmnprst".contains(&w[n - 1]) && is_vowel(w[n - 2]) && !is_vowel(w[n - 3]) && is_vowel(s0) {
        out.push(format!("{word}{}{suf}", w[n - 1] as char));
    }
    // y → i before certain suffixes.
    if word.ends_with('y') && matches!(suf, "ed" | "er" | "es" | "ness") {
        out.push(format!("{}i{suf}", &word[..word.len() - 1]));
    }
    out
}

/// Candidate base words formed by stripping `suf` from `word`.
fn candidates_backward(word: &str, suf: &str) -> Vec<String> {
    if !word.ends_with(suf) || word.len() <= suf.len() + 1 {
        return Vec::new();
    }
    let base = &word[..word.len() - suf.len()];
    let b = base.as_bytes();
    let mut out = vec![base.to_string(), format!("{base}e")];
    // Un-double the final consonant.
    if b.len() >= 2 && b[b.len() - 1] == b[b.len() - 2] {
        out.push(base[..base.len() - 1].to_string());
    }
    // Restore y from i.
    if base.ends_with('i') {
        out.push(format!("{}y", &base[..base.len() - 1]));
    }
    out
}

/// Morphological relatives of `word` common enough to ride along, each once, in discovery order.
fn find_relatives(word: &str, freqs: &Freqs) -> Vec<String> {
    let mut relatives: Vec<String> = Vec::new();
    let forward = SUFFIXES.iter().flat_map(|suf| candidates_forward(word, suf));
    let backward = SUFFIXES.iter().flat_map(|suf| candidates_backward(word, suf));
    for candidate in forward.chain(backward) {
        if freqs.contains(&candidate)
            && freqs.get(&candidate) >= MIN_FREQ
            && !FALSE_PAIRS.contains(&(word, candidate.as_str()))
            && !relatives.contains(&candidate)
        {
            relatives.push(candidate);
        }
    }
    relatives
}

/// Splits the chord's fingers among `all_words` (most common first): the most common word takes the easiest finger(s), rarer words the harder ones.
fn assign_fingers(all_words: &[(String, u64)], fingers: &[Finger]) -> Vec<(String, Vec<Finger>)> {
    // Fingers grouped by difficulty tier, easiest tier first (`fingers` is already sorted by difficulty).
    let mut tiers: Vec<Vec<Finger>> = Vec::new();
    for &f in fingers {
        match tiers.last_mut() {
            Some(t) if t[0].difficulty == f.difficulty => t.push(f),
            _ => tiers.push(vec![f]),
        }
    }
    let n_words = all_words.len();
    let n_tiers = tiers.len();
    let word = |i: usize| all_words[i].0.clone();

    if n_words == 2 {
        // Easy fingers → the common word, hard finger(s) → the rare one.
        let has_ring = fingers.iter().any(|f| f.difficulty == 4);
        let threshold = if has_ring { 4 } else { 3 };
        let mut easy: Vec<Finger> = fingers.iter().copied().filter(|f| f.difficulty < threshold).collect();
        let mut hard: Vec<Finger> = fingers.iter().copied().filter(|f| f.difficulty >= threshold).collect();
        if hard.is_empty() {
            hard.push(easy.pop().expect("a ride-along chord has at least two fingers"));
        }
        return vec![(word(0), easy), (word(1), hard)];
    }

    // N words, M tiers: the most common word gets the easiest tier(s), one tier per remaining word (least common → hardest).
    if n_words <= n_tiers {
        let easy_tiers = n_tiers - (n_words - 1);
        let mut assignments = vec![(word(0), tiers[..easy_tiers].concat())];
        for (i, tier) in tiers.iter().enumerate().skip(easy_tiers) {
            assignments.push((word(i - easy_tiers + 1), tier.clone()));
        }
        return assignments;
    }

    // More words than tiers: one word per easy tier; the remaining words each take one finger of the hardest tier, and words beyond its finger count are dropped.
    let mut assignments: Vec<(String, Vec<Finger>)> = Vec::new();
    for (i, tier) in tiers[..n_tiers - 1].iter().enumerate() {
        assignments.push((word(i), tier.clone()));
    }
    let hardest = &tiers[n_tiers - 1];
    for ((w, _), &f) in all_words[n_tiers - 1..].iter().zip(hardest) {
        assignments.push((w.clone(), vec![f]));
    }
    assignments
}

/// `1234567` → `1,234,567`.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

struct Opportunity {
    word: String,
    left: u32,
    right: u32,
    fingers: Vec<Finger>,
    relatives: Vec<String>,
    total_freq: u64,
}

fn main() {
    let root: PathBuf = std::env::args().nth(1).map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
    let briefs = parse_briefs(&root);
    let freqs = parse_freqs(&root);
    let claimed = parse_ordered_claimed(&root);
    let mut brief_words: Vec<String> = briefs.iter().map(|(w, _, _)| w.clone()).collect();
    brief_words.sort();

    // Every ride-along opportunity.
    let mut raw: Vec<Opportunity> = Vec::new();
    for (word, left, right) in &briefs {
        if has(&claimed, word) {
            continue;
        }
        let fingers = chord_fingers(*left, *right);
        if fingers.len() < 2 {
            continue;
        }
        // Not already claimed, not the brief word itself, not a separately auto-assigned brief.
        let mut relatives: Vec<String> = find_relatives(word, &freqs)
            .into_iter()
            .filter(|r| !has(&claimed, r) && r != word && !has(&brief_words, r))
            .collect();
        if relatives.is_empty() {
            continue;
        }
        relatives.sort_by(|a, b| freqs.get(b).cmp(&freqs.get(a)));

        // How many fit: the brief word takes the easiest tier; each further tier holds one relative, and when there are more relatives than tiers each finger of the hardest tier can hold one.
        let mut tier_set: Vec<u8> = fingers.iter().map(|f| f.difficulty).collect();
        tier_set.dedup(); // `fingers` is sorted by difficulty, so equal tiers are adjacent
        let max_relatives = if tier_set.len() <= 1 {
            // One difficulty tier: can still split across 2+ fingers.
            fingers.len() - 1
        } else {
            let hardest_tier = tier_set[tier_set.len() - 1];
            let hardest_count = fingers.iter().filter(|f| f.difficulty == hardest_tier).count();
            let available_tiers = tier_set.len() - 1;
            if relatives.len() > available_tiers { available_tiers - 1 + hardest_count } else { available_tiers }
        };
        relatives.truncate(max_relatives);
        if relatives.is_empty() {
            continue;
        }
        let total_freq = relatives.iter().map(|r| freqs.get(r)).sum();
        raw.push(Opportunity { word: word.clone(), left: *left, right: *right, fingers, relatives, total_freq });
    }

    // A relative offered by several chords stays only on the chord whose brief word is most common (the first such chord on a tie).
    let mut best_chord: Vec<(String, u64, usize)> = Vec::new(); // (relative, brief word freq, index into raw)
    for (i, opp) in raw.iter().enumerate() {
        let brief_freq = freqs.get(&opp.word);
        for rel in &opp.relatives {
            match best_chord.iter_mut().find(|(r, _, _)| r == rel) {
                Some(entry) => {
                    if brief_freq > entry.1 {
                        (entry.1, entry.2) = (brief_freq, i);
                    }
                }
                None => best_chord.push((rel.clone(), brief_freq, i)),
            }
        }
    }
    let mut opportunities: Vec<Opportunity> = Vec::new();
    for (i, mut opp) in raw.into_iter().enumerate() {
        opp.relatives.retain(|r| best_chord.iter().any(|(br, _, bi)| br == r && *bi == i));
        if opp.relatives.is_empty() {
            continue;
        }
        opp.total_freq = opp.relatives.iter().map(|r| freqs.get(r)).sum();
        opportunities.push(opp);
    }
    opportunities.sort_by(|a, b| b.total_freq.cmp(&a.total_freq));

    // ── Rust snippets ──
    println!("    // ─── Free morphological ride-alongs ({} sets) ────────", opportunities.len());
    println!("    // Each set reuses an existing auto-assigned brief chord.");
    println!("    // The brief word keeps the easy finger(s); morphological");
    println!("    // relatives ride on harder fingers at zero slot cost.");

    let mut claimed_lines: Vec<String> = Vec::new();
    let mut total_relatives = 0;
    for opp in &opportunities {
        let mut all_words: Vec<(String, u64)> = vec![(opp.word.clone(), freqs.get(&opp.word))];
        all_words.extend(opp.relatives.iter().map(|r| (r.clone(), freqs.get(r))));
        all_words.sort_by(|a, b| b.1.cmp(&a.1));

        let assignments = assign_fingers(&all_words, &opp.fingers);

        let word_list: Vec<String> = all_words.iter().map(|(w, f)| format!("{w}({})", thousands(*f))).collect();
        println!("    // {}", word_list.join(" / "));
        for (w, assigned) in &assignments {
            for f in assigned {
                println!("    (0b{:04b}, 0b{:05b}, scan::{}, \"{w}\"),", opp.left, opp.right, f.name);
            }
            claimed_lines.push(format!("    (0b{:05b}, 0b{:04b}, \"{w}\"),", opp.right, opp.left));
        }
        total_relatives += opp.relatives.len();
    }

    println!();
    println!("    // {} sets, {total_relatives} ride-along words", opportunities.len());
    println!();
    println!("{}", "=".repeat(72));
    println!("// Add to ORDERED_CLAIMED in gen_briefs.rs:");
    println!("    // Free morphological ride-alongs");
    for line in &claimed_lines {
        println!("{line}");
    }

    eprintln!("\n// Total: {} ORDERED_CLAIMED entries", claimed_lines.len());
}
