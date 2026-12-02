use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::OnceLock;

use arabic_reshaper::ArabicReshaper;
use unicode_bidi::{BidiInfo, Level};

#[derive(Clone, Debug)]
pub struct VisualLine {

    pub text: String,

    pub v2l: Vec<usize>,

    pub l2v: Vec<usize>,
}

impl VisualLine {

    pub fn visual_col(&self, logical: usize) -> usize {
        if logical >= self.l2v.len() {
            self.text.chars().count()
        } else {
            self.l2v[logical]
        }
    }

    pub fn logical_col(&self, visual: usize) -> usize {
        if visual >= self.v2l.len() {
            self.v2l.len()
        } else {
            self.v2l[visual]
        }
    }
}

pub fn has_arabic(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c,
            '\u{0600}'..='\u{06FF}'
            | '\u{0750}'..='\u{077F}'
            | '\u{08A0}'..='\u{08FF}'
            | '\u{FB50}'..='\u{FDFF}'
            | '\u{FE70}'..='\u{FEFF}'
        )
    })
}

fn reshaper() -> &'static ArabicReshaper<'static> {
    static RESHAPER: OnceLock<ArabicReshaper<'static>> = OnceLock::new();
    RESHAPER.get_or_init(|| {
        let mut reshaper = ArabicReshaper::new();

        reshaper.configuration.insert("delete_harakat", false);
        reshaper.configuration.insert("delete_tatweel", false);
        reshaper.configuration.insert("shift_harakat_position", false);
        reshaper.configuration.insert("support_ligatures", false);
        reshaper.configuration.insert("support_zwj", false);
        reshaper
    })
}

pub fn visual(text: &str) -> Option<VisualLine> {
    if !has_arabic(text) {
        return None;
    }

    let chars: Vec<char> = text.chars().collect();
    let shaped: Vec<char> = reshaper().reshape(text).chars().collect();
    if shaped.len() != chars.len() {
        return None;
    }

    let bidi = BidiInfo::new(text, None);
    let para = bidi.paragraphs.first()?;
    let levels: Vec<Level> = bidi.reordered_levels_per_char(para, para.range.clone());
    if levels.len() != chars.len() {
        return None;
    }
    let order = BidiInfo::reorder_visual(&levels);
    if order.len() != chars.len() {
        return None;
    }

    let mut display = String::with_capacity(text.len());
    let mut v2l = Vec::with_capacity(chars.len());
    let mut l2v = vec![0usize; chars.len()];
    for (visual_idx, &logical_idx) in order.iter().enumerate() {
        if logical_idx >= shaped.len() {
            return None;
        }
        display.push(shaped[logical_idx]);
        v2l.push(logical_idx);
        l2v[logical_idx] = visual_idx;
    }

    Some(VisualLine {
        text: display,
        v2l,
        l2v,
    })
}

#[derive(Default)]
pub struct VisualCache {
    entries: HashMap<u64, Option<VisualLine>>,
}

impl VisualCache {
    pub fn get(&mut self, text: &str) -> Option<VisualLine> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        let key = hasher.finish();
        if let Some(cached) = self.entries.get(&key) {
            return cached.clone();
        }
        let value = visual(text);
        if self.entries.len() > 4000 {
            self.entries.clear();
        }
        self.entries.insert(key, value.clone());
        value
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
