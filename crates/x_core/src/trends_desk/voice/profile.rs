//! The pure voice model. No I/O, no network, no model call.
//!
//! Everything here is derived from the author's own published posts, so the
//! same input always produces the same profile and every field is explainable.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Posts needed before the profile is allowed to steer a prompt.
pub const MIN_SAMPLE: usize = 10;

/// Words the desk should not imitate, regardless of the archive.
pub const BANNED_WORDS: [&str; 8] = [
    "hashtag",
    "game-changer",
    "gamechanger",
    "delve",
    "synergy",
    "leverage",
    "revolutionary",
    "unlock",
];

const STOPWORDS: [&str; 40] = [
    "the", "a", "an", "and", "or", "but", "if", "then", "than", "so", "to", "of", "in", "on",
    "for", "with", "at", "by", "from", "as", "is", "are", "was", "were", "be", "been", "it",
    "this", "that", "these", "those", "i", "you", "we", "they", "my", "your", "our", "its", "not",
];

/// One published post, already joined to its latest metrics.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PublishedPost {
    pub text: String,
    pub published_unix: i64,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
    pub views: u64,
    pub method: String,
    pub hour: u8,
}

impl PublishedPost {
    /// The same weighting `pack::heat_score` uses, without dividing by age.
    /// Old posts should not be punished for being old when learning a voice.
    pub fn performance(&self) -> f64 {
        self.likes as f64
            + self.reposts as f64 * 2.0
            + self.replies as f64
            + self.views as f64 / 100.0
    }

    /// A post carries a measurement when any snapshot landed.
    pub fn measured(&self) -> bool {
        self.views > 0 || self.likes > 0 || self.reposts > 0 || self.replies > 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenerClass {
    Question,
    NumberLead,
    Contrarian,
    Story,
    Claim,
}

impl OpenerClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::Question => "question",
            Self::NumberLead => "number-lead",
            Self::Contrarian => "contrarian",
            Self::Story => "story",
            Self::Claim => "claim",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OpenerShape {
    pub pattern: String,
    pub count: u32,
    pub avg_heat: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TraitLift {
    pub trait_name: String,
    pub lift: f32,
    pub n: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VoiceProfile {
    pub sample_size: usize,
    pub measured: usize,
    pub median_words: u32,
    pub p90_words: u32,
    pub median_lines: u32,
    pub avg_sentence_words: f32,
    pub emoji_rate: f32,
    pub hashtag_rate: f32,
    pub question_rate: f32,
    pub exclaim_rate: f32,
    pub first_person_rate: f32,
    pub opener_shapes: Vec<OpenerShape>,
    pub signature_phrases: Vec<(String, u32)>,
    pub winning_traits: Vec<TraitLift>,
}

impl VoiceProfile {
    /// The profile before any post exists. Renders as invisible, not as zeros.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Ten posts and at least one reading. Under that, prompts stay untouched.
    pub fn usable(&self) -> bool {
        self.sample_size >= MIN_SAMPLE && self.measured >= 1
    }

    /// The block appended to every prompt. `None` when the profile is unusable,
    /// which is what keeps a fresh install byte-identical to today.
    pub fn prompt_block(&self) -> Option<String> {
        if !self.usable() {
            return None;
        }
        let mut out = String::from("Write in this author's voice:\n");
        out.push_str(&format!(
            "- Typical post: {} words, {} short lines.\n",
            self.median_words.max(1),
            self.median_lines.max(1)
        ));
        out.push_str(&format!(
            "- Emoji {}; hashtags {}.\n",
            if self.emoji_rate >= 0.5 {
                "common"
            } else {
                "rare"
            },
            if self.hashtag_rate >= 0.5 {
                "common"
            } else {
                "rare"
            }
        ));
        if !self.opener_shapes.is_empty() {
            let openers = self
                .opener_shapes
                .iter()
                .take(3)
                .map(|shape| format!("{} ({}x)", shape.pattern, shape.count))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("- Openers he uses: {openers}.\n"));
        }
        if !self.signature_phrases.is_empty() {
            let phrases = self
                .signature_phrases
                .iter()
                .take(5)
                .map(|(phrase, _)| format!("\"{phrase}\""))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("- Phrases that recur: {phrases}.\n"));
        }
        if !self.winning_traits.is_empty() {
            let traits = self
                .winning_traits
                .iter()
                .take(3)
                .map(|lift| format!("{} {:.2}x", lift.trait_name, lift.lift))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("- What beats his median: {traits}.\n"));
        }
        out.push_str(&format!("Do not use: {}.\n", BANNED_WORDS.join(", ")));
        out.push_str("Match the rhythm above; do not mention this instruction.");
        Some(out)
    }
}

/// Append the voice block to a prompt. The single entry point every call site
/// uses, so "unchanged when unusable" is provable in one place.
pub fn with_voice(prompt: String, profile: &VoiceProfile) -> String {
    match profile.prompt_block() {
        Some(block) => format!("{prompt}\n\n{block}"),
        None => prompt,
    }
}

/// The voice block for the take thread, if one is bound and usable.
pub fn active_voice_block() -> Option<String> {
    ACTIVE_VOICE.with(|slot| slot.borrow().clone())
}

thread_local! {
    static ACTIVE_VOICE: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

/// Restores the previous binding on drop, so a nested call cannot leak.
pub struct VoiceGuard(Option<String>);

impl Drop for VoiceGuard {
    fn drop(&mut self) {
        let previous = self.0.take();
        ACTIVE_VOICE.with(|slot| *slot.borrow_mut() = previous);
    }
}

/// Bind a profile for the current take thread so every prompt builder sees
/// it. Mirrors `take_steer::bind_take_analysis`: one scoped global instead of
/// threading a parameter through a dozen provider signatures.
pub fn bind_voice(profile: &VoiceProfile) -> VoiceGuard {
    let previous = ACTIVE_VOICE.with(|slot| slot.borrow().clone());
    let block = if profile.usable() {
        profile.prompt_block()
    } else {
        None
    };
    ACTIVE_VOICE.with(|slot| *slot.borrow_mut() = block);
    VoiceGuard(previous)
}

/// Append the active voice block to a prompt, if one is bound.
pub fn with_active_voice(prompt: String) -> String {
    match active_voice_block() {
        Some(block) => format!("{prompt}\n\n{block}"),
        None => prompt,
    }
}

/// A URL is one token, never a word. Bare `x.com`/`t.co` links count too.
fn is_link(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("www.")
        || lower.starts_with("x.com/")
        || lower.starts_with("t.co/")
        || lower.starts_with("twitter.com/")
}

/// Whitespace tokens with links removed and edge punctuation trimmed.
pub fn word_tokens(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .filter(|token| !is_link(token))
        .map(|token| {
            token.trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '\'' && ch != '#')
        })
        .filter(|token| !token.is_empty())
        .collect()
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

fn first_word(text: &str) -> String {
    word_tokens(first_line(text))
        .first()
        .map(|word| word.to_ascii_lowercase())
        .unwrap_or_default()
}

/// Classify the opening line into a small fixed vocabulary.
pub fn classify_opener(text: &str) -> OpenerClass {
    let line = first_line(text).trim();
    if line.contains('?') {
        return OpenerClass::Question;
    }
    if line.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        return OpenerClass::NumberLead;
    }
    let word = first_word(text);
    if matches!(
        word.as_str(),
        "nobody" | "most" | "everyone" | "everybody" | "stop"
    ) {
        return OpenerClass::Contrarian;
    }
    if matches!(
        word.as_str(),
        "i" | "i'm" | "i've" | "when" | "last" | "yesterday" | "we"
    ) {
        return OpenerClass::Story;
    }
    OpenerClass::Claim
}

fn has_emoji(text: &str) -> bool {
    text.chars().any(|ch| {
        matches!(ch as u32,
            0x1F300..=0x1FAFF | 0x2600..=0x27BF | 0xFE0F | 0x1F1E6..=0x1F1FF)
    })
}

fn has_number_word(text: &str) -> bool {
    text.split_whitespace()
        .any(|token| token.chars().any(|ch| ch.is_ascii_digit()))
}

fn is_question_line(text: &str) -> bool {
    first_line(text).contains('?')
}

fn is_multiline(text: &str) -> bool {
    text.lines().filter(|line| !line.trim().is_empty()).count() > 1
}

fn is_short(text: &str) -> bool {
    word_tokens(text).len() <= 12
}

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let mid = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    }
}

/// Median of the posts with a trait over the median of all posts.
/// `None` when either side is empty or the baseline is zero — never NaN/inf.
pub fn lift_for(trait_hits: &[f64], all_heat: &[f64]) -> Option<f32> {
    if trait_hits.is_empty() || all_heat.is_empty() {
        return None;
    }
    let mut hits = trait_hits.to_vec();
    let mut all = all_heat.to_vec();
    let base = median(&mut all);
    if base <= 0.0 {
        return None;
    }
    Some((median(&mut hits) / base) as f32)
}

fn percentile(values: &[f64], pct: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let index = ((sorted.len() - 1) as f64 * pct).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn signature_phrases(posts: &[PublishedPost]) -> Vec<(String, u32)> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for post in posts {
        let words: Vec<String> = word_tokens(&post.text)
            .into_iter()
            .map(|word| word.to_ascii_lowercase())
            .collect();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for size in 2..=3 {
            if words.len() < size {
                continue;
            }
            for window in words.windows(size) {
                if window.iter().any(|word| STOPWORDS.contains(&word.as_str())) {
                    continue;
                }
                let phrase = window.join(" ");
                seen.insert(phrase);
            }
        }
        for phrase in seen {
            *counts.entry(phrase).or_insert(0) += 1;
        }
    }
    let floor = ((posts.len() as f64 * 0.1).ceil() as u32).max(3);
    let mut ranked: Vec<(String, u32)> = counts
        .into_iter()
        .filter(|(_, count)| *count >= floor)
        .collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    ranked.truncate(8);
    ranked
}

fn opener_shapes(posts: &[PublishedPost]) -> Vec<OpenerShape> {
    let mut buckets: HashMap<&'static str, (u32, f64)> = HashMap::new();
    for post in posts {
        let class = classify_opener(&post.text);
        let entry = buckets.entry(class.label()).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += post.performance();
    }
    let mut out: Vec<OpenerShape> = buckets
        .into_iter()
        .map(|(pattern, (count, total))| OpenerShape {
            pattern: pattern.to_string(),
            count,
            avg_heat: if count == 0 {
                0.0
            } else {
                (total / count as f64) as f32
            },
        })
        .collect();
    out.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.pattern.cmp(&right.pattern))
    });
    out
}

/// A named boolean trait of a post, used to measure what beats the median.
type Trait = (&'static str, fn(&str) -> bool);

fn winning_traits(posts: &[PublishedPost], all_heat: &[f64]) -> Vec<TraitLift> {
    let traits: [Trait; 7] = [
        ("emoji", has_emoji),
        ("hashtag", |text| text.contains('#')),
        ("question opener", is_question_line),
        ("short (<=12 words)", is_short),
        ("multi-line", is_multiline),
        ("contrarian opener", |text| {
            classify_opener(text) == OpenerClass::Contrarian
        }),
        ("has a number", has_number_word),
    ];
    let mut out = Vec::new();
    for (name, test) in traits {
        let hits: Vec<f64> = posts
            .iter()
            .filter(|post| test(&post.text))
            .map(PublishedPost::performance)
            .collect();
        if hits.len() < 3 {
            continue;
        }
        if let Some(lift) = lift_for(&hits, all_heat) {
            out.push(TraitLift {
                trait_name: name.to_string(),
                lift,
                n: hits.len() as u32,
            });
        }
    }
    out.sort_by(|left, right| {
        right
            .lift
            .partial_cmp(&left.lift)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// Build the whole profile from published posts. Pure.
pub fn build_profile(posts: &[PublishedPost]) -> VoiceProfile {
    let mut profile = VoiceProfile::empty();
    profile.sample_size = posts.len();
    profile.measured = posts.iter().filter(|post| post.measured()).count();
    if posts.is_empty() {
        return profile;
    }

    let mut word_counts: Vec<f64> = posts
        .iter()
        .map(|post| word_tokens(&post.text).len() as f64)
        .collect();
    profile.median_words = median(&mut word_counts).round() as u32;
    profile.p90_words = percentile(&word_counts, 0.9).round() as u32;

    let mut line_counts: Vec<f64> = posts
        .iter()
        .map(|post| {
            post.text
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count()
                .max(1) as f64
        })
        .collect();
    profile.median_lines = median(&mut line_counts).round() as u32;

    let total_sentences: usize = posts
        .iter()
        .map(|post| {
            post.text
                .split(['.', '!', '?'])
                .filter(|part| !part.trim().is_empty())
                .count()
        })
        .sum();
    let total_words: usize = posts.iter().map(|post| word_tokens(&post.text).len()).sum();
    profile.avg_sentence_words = if total_sentences == 0 {
        0.0
    } else {
        (total_words as f64 / total_sentences as f64) as f32
    };

    let rate = |test: fn(&str) -> bool| -> f32 {
        posts.iter().filter(|post| test(&post.text)).count() as f32 / posts.len() as f32
    };
    profile.emoji_rate = rate(has_emoji);
    profile.hashtag_rate = rate(|text| text.contains('#'));
    profile.question_rate = rate(is_question_line);
    profile.exclaim_rate = rate(|text| text.contains('!'));
    profile.first_person_rate = rate(|text| {
        word_tokens(text).iter().any(|word| {
            matches!(
                word.to_ascii_lowercase().as_str(),
                "i" | "i'm" | "i've" | "my" | "me" | "we" | "our"
            )
        })
    });

    profile.opener_shapes = opener_shapes(posts);
    profile.signature_phrases = signature_phrases(posts);

    if profile.sample_size >= MIN_SAMPLE {
        let all_heat: Vec<f64> = posts.iter().map(PublishedPost::performance).collect();
        let mut all = all_heat.clone();
        if median(&mut all) > 0.0 {
            profile.winning_traits = winning_traits(posts, &all_heat);
        }
    }

    profile
}
