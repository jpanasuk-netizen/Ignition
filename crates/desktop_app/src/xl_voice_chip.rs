//! The "sounds like you" chip for a draft in Post Studio.
//!
//! Split out of `xl_post_studio.rs` so that file stays within its budget,
//! and so the chip has one home with its own headless tests.

use termy_x::trends_desk::{StyleScore, VoiceProfile, score};

/// The chip text: the style score against the learned profile.
pub(crate) fn chip_label(scored: &StyleScore) -> String {
    format!("sounds like you · {}", scored.total)
}

/// Below 60 the chip tints amber; at 60 or above it reads as a match.
pub(crate) fn chip_is_weak(scored: &StyleScore) -> bool {
    scored.total < 60
}

/// The chip for the draft in the editor right now. `None` under the sample
/// floor, because a score with no archive behind it would be a fake number.
pub(crate) fn live_chip(text: &str, voice: &VoiceProfile) -> Option<String> {
    if !voice.usable() || text.trim().is_empty() {
        return None;
    }
    Some(chip_label(&score(text, voice)))
}

/// Whether the live chip should tint amber. Callers only ask after `live_chip`
/// returned `Some`, so an unusable profile is not a concern here.
pub(crate) fn live_chip_is_weak(text: &str, voice: &VoiceProfile) -> bool {
    if !voice.usable() {
        return false;
    }
    chip_is_weak(&score(text, voice))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chip_label_reads_as_a_voice_match() {
        let scored = StyleScore {
            total: 87,
            parts: vec![],
        };
        assert_eq!(chip_label(&scored), "sounds like you · 87");
        assert!(!chip_is_weak(&scored));
    }

    #[test]
    fn chip_is_weak_under_sixty() {
        let low = StyleScore {
            total: 41,
            parts: vec![],
        };
        assert!(chip_is_weak(&low));
    }

    /// Under the sample floor there is no chip, because a score with no
    /// archive behind it would be a fabricated number.
    #[test]
    fn live_chip_is_absent_until_the_archive_is_usable() {
        let empty = VoiceProfile::empty();
        assert!(live_chip("ship it", &empty).is_none());
    }
}
