//! Rate a draft against the profile. Deterministic, no model call.

use serde::{Deserialize, Serialize};

use super::profile::{BANNED_WORDS, VoiceProfile, classify_opener, word_tokens};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StyleScore {
    pub total: u8,
    pub parts: Vec<(String, i16)>,
}

fn weight(parts: &mut Vec<(String, i16)>, name: &str, delta: i16) {
    if delta != 0 {
        parts.push((name.to_string(), delta));
    }
}

fn within(value: f32, target: f32, tolerance: f32) -> bool {
    (value - target).abs() <= target * tolerance
}

/// The profile's dominant opener class, if the archive has one.
fn dominant_opener(profile: &VoiceProfile) -> Option<&str> {
    profile
        .opener_shapes
        .iter()
        .max_by_key(|shape| shape.count)
        .map(|shape| shape.pattern.as_str())
}

/// Score any draft 0..=100 against the author's own shape.
pub fn score(text: &str, profile: &VoiceProfile) -> StyleScore {
    if profile.sample_size == 0 {
        return StyleScore {
            total: 50,
            parts: vec![("no-profile".to_string(), 0)],
        };
    }
    let tokens = word_tokens(text);
    if tokens.is_empty() {
        return StyleScore {
            total: 50,
            parts: vec![("empty".to_string(), 0)],
        };
    }

    let mut parts: Vec<(String, i16)> = Vec::new();
    let words = tokens.len() as f32;
    let target = profile.median_words.max(1) as f32;
    let lines = text.lines().filter(|line| !line.trim().is_empty()).count().max(1) as f32;
    let line_target = profile.median_lines.max(1) as f32;

    // Length fit: full marks inside ±40% of the median, penalty outside.
    if within(words, target, 0.4) {
        weight(&mut parts, "length", 25);
    } else {
        let overshoot = ((words - target).abs() / target).min(2.0);
        weight(&mut parts, "length", -((overshoot * 25.0) as i16));
    }

    // Line shape: within one line of the median.
    if (lines - line_target).abs() <= 1.0 {
        weight(&mut parts, "line shape", 15);
    } else {
        weight(&mut parts, "line shape", -10);
    }

    let has_emoji = text
        .chars()
        .any(|ch| matches!(ch as u32, 0x1F300..=0x1FAFF | 0x2600..=0x27BF));
    let wants_emoji = profile.emoji_rate >= 0.5;
    weight(
        &mut parts,
        "emoji",
        if has_emoji == wants_emoji { 15 } else { -10 },
    );

    let has_tag = text.contains('#');
    let wants_tag = profile.hashtag_rate >= 0.5;
    weight(
        &mut parts,
        "hashtags",
        if has_tag == wants_tag { 15 } else { -15 },
    );

    if let Some(dominant) = dominant_opener(profile) {
        let mine = classify_opener(text).label();
        weight(
            &mut parts,
            "opener",
            if mine == dominant { 10 } else { -5 },
        );
    }

    // Signature phrases: each known phrase is worth points, up to two.
    let lower = text.to_ascii_lowercase();
    let mut phrase_hits = 0i16;
    for (phrase, _) in &profile.signature_phrases {
        if lower.contains(&phrase.to_ascii_lowercase()) {
            phrase_hits += 1;
            if phrase_hits == 2 {
                break;
            }
        }
    }
    weight(&mut parts, "signature", phrase_hits * 10);

    // Banned words are a hard penalty each.
    let mut banned = 0i16;
    for word in BANNED_WORDS {
        if lower.contains(word) {
            banned += 1;
        }
    }
    weight(&mut parts, "banned", -15 * banned);

    let total: i32 = 50 + parts.iter().map(|(_, delta)| *delta as i32).sum::<i32>();
    StyleScore {
        total: total.clamp(0, 100) as u8,
        parts,
    }
}

/// The worst two parts, for a tooltip.
pub fn worst_parts(score: &StyleScore) -> Vec<(String, i16)> {
    let mut signed: Vec<(String, i16)> = score
        .parts
        .iter()
        .filter(|(_, delta)| *delta < 0)
        .cloned()
        .collect();
    signed.sort_by_key(|(_, delta)| *delta);
    signed.truncate(2);
    signed
}

/// Score one draft and describe the two weakest signals in one line, so a
/// low chip explains itself instead of just being amber.
pub fn score_note(text: &str, profile: &VoiceProfile) -> (StyleScore, Option<String>) {
    let scored = score(text, profile);
    let worst = worst_parts(&scored);
    if worst.is_empty() {
        return (scored, None);
    }
    let note = worst
        .iter()
        .map(|(name, delta)| format!("{name} {delta}"))
        .collect::<Vec<_>>()
        .join(", ");
    (scored, Some(note))
}
