//! Pure text and status helpers for Post Studio.
//!
//! Split out of `xl_post_studio.rs` so that file stays within its line
//! budget. Nothing here touches `TrendsDesk` state; every function is a
//! string in, string out, so they stay headlessly testable.

use termy_x::draft_edit::Motion;

pub(crate) fn studio_clip(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        flat
    } else {
        format!(
            "{}…",
            flat.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    }
}

pub(crate) fn studio_motion(key: &str, command: bool) -> Option<Motion> {
    Some(match (key, command) {
        ("left", false) => Motion::Left,
        ("right", false) => Motion::Right,
        ("left", true) => Motion::WordLeft,
        ("right", true) => Motion::WordRight,
        ("up", _) => Motion::Up,
        ("down", _) => Motion::Down,
        ("home", false) => Motion::Home,
        ("end", false) => Motion::End,
        ("home", true) => Motion::DocStart,
        ("end", true) => Motion::DocEnd,
        _ => return None,
    })
}

/// Whether Draft can run, and from what. An explicit idea always wins; with
/// nothing typed, the draft runs off the account's niche — Draft should never
/// dead-end just because the user skipped the form.
pub(crate) fn draft_source(
    topic: &str,
    idea: &str,
    notes: &str,
    focus: &str,
) -> Result<&'static str, String> {
    if !topic.trim().is_empty() || !idea.trim().is_empty() || !notes.trim().is_empty() {
        return Ok("your idea");
    }
    if !focus.trim().is_empty() {
        return Ok("your niche");
    }
    Err(
        "Set your niche once in Settings → WHAT YOU WRITE ABOUT, and Draft works from anywhere."
            .to_string(),
    )
}

/// How many drafts read in the tone they were written for: the second half
/// of the landing status, so "3 Spicy angles ready" is also confirmed.
pub(crate) fn tone_tally(texts: &[String], tone: &str) -> String {
    let name = termy_x::trends_desk::tone_name(tone);
    let total = texts.len();
    let landed = texts
        .iter()
        .filter(|text| {
            termy_x::trends_desk::tone_read(text, tone).is_some_and(|read| read.landed())
        })
        .count();
    match (total, landed) {
        (0, _) => String::new(),
        (1, 1) => format!("it reads {name} ✓."),
        (1, _) => format!("it does not read clearly {name} yet — press Draft again or Punchier."),
        (_, 0) => format!("none read clearly {name} yet — press Draft again or Punchier."),
        _ if landed == total => format!("all {total} read {name} ✓."),
        _ => format!("{landed} of {total} read {name} ✓."),
    }
}

/// For a one-text rewrite: ", reads Spicy ✓" when it does, nothing when not.
pub(crate) fn tone_kept_note(text: &str, tone: &str) -> String {
    match termy_x::trends_desk::tone_read(text, tone) {
        Some(read) if read.landed() => format!(", reads {} ✓", read.tone),
        _ => String::new(),
    }
}

/// What the status line says while a publish runs. OpenCLI drives Chrome and
/// can honestly take up to three minutes; a frozen "Publishing…" reads as
/// broken, so the line escalates with elapsed time and what to check.
pub(crate) fn publish_status_line(elapsed_secs: u64) -> String {
    if elapsed_secs < 20 {
        format!("Publishing to X… {elapsed_secs}s")
    } else if elapsed_secs < 75 {
        format!(
            "Publishing to X… {elapsed_secs}s. This usually takes 20-60 seconds — OpenCLI is driving Chrome."
        )
    } else {
        format!(
            "Still publishing… {elapsed_secs}s. If your desk Chrome window shows a login or permission prompt, finish it there. X publishing gives up at 3 minutes and reports why."
        )
    }
}

/// X quietly refuses repeat text and fast retries. When a failure looks like
/// that, say it in the same breath as the error, not in a docs page.
pub(crate) fn publish_failure_hint(error: &str) -> String {
    let lower = error.to_lowercase();
    if lower.contains("selector not found") || lower.contains("tweettextarea") {
        return " OpenCLI never found X's compose box — it already retried once automatically. If this repeats, check the Ignition Chrome window for a stuck dialog, or update OpenCLI (a v2.0 is available).".to_string();
    }
    let rejected = [
        "duplicate",
        "rate limit",
        "blocked",
        "spam",
        "too many",
        "try again",
        "not authorized",
    ]
    .iter()
    .any(|word| lower.contains(word));
    if rejected {
        " X often blocks repeat or rapid posts — change a few words, wait a minute, then send again.".to_string()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draft must always have something to run on. The old guard refused to
    /// run until the user filled Topic/Idea/Notes, which read as "the button
    /// does not work".
    #[test]
    fn draft_always_has_a_source_until_the_niche_is_empty() {
        assert_eq!(draft_source("AI", "", "", ""), Ok("your idea"));
        assert_eq!(
            draft_source("", "the sponge trick", "", ""),
            Ok("your idea")
        );
        assert_eq!(
            draft_source("", "", "a story from today", ""),
            Ok("your idea")
        );
        assert_eq!(draft_source("", "", "", "AI"), Ok("your niche"));
        assert_eq!(draft_source("  ", "", "  ", "  law  "), Ok("your niche"));
        let empty = draft_source("", "", "", "");
        assert!(empty.is_err());
        assert!(
            empty
                .unwrap_err()
                .contains("Settings → WHAT YOU WRITE ABOUT")
        );
    }

    /// A send that takes a minute must never look frozen: the line ticks
    /// with real seconds, then explains what to check.
    #[test]
    fn publish_status_ticks_and_escalates() {
        let early = publish_status_line(3);
        assert!(early.contains("3s"), "{early}");
        assert!(
            !early.contains("usually"),
            "no lecture in the first seconds"
        );
        let middle = publish_status_line(40);
        assert!(
            middle.contains("40s") && middle.contains("20-60 seconds"),
            "{middle}"
        );
        let late = publish_status_line(90);
        assert!(late.contains("90s"), "{late}");
        assert!(
            late.contains("Chrome") && late.contains("3 minutes"),
            "the long wait names the thing to check: {late}"
        );
    }

    /// The landing status confirms the tone with a count, never a guess.
    #[test]
    fn landing_status_counts_drafts_that_read_in_tone() {
        let spicy = vec![
            "Most advice is wrong. Ship less.".to_string(),
            "I think maybe routines help.".to_string(),
            "Stop planning. Start shipping.".to_string(),
        ];
        assert_eq!(tone_tally(&spicy, "Spicy"), "2 of 3 read Spicy ✓.");
        let both = vec![spicy[0].clone(), spicy[2].clone()];
        assert_eq!(tone_tally(&both, "spicy"), "all 2 read Spicy ✓.");
        assert!(tone_tally(&[spicy[1].clone()], "Spicy").contains("does not read clearly Spicy"));
        assert!(tone_tally(&[], "Spicy").is_empty());
        assert_eq!(
            tone_kept_note("Stop writing long prompts.", "Spicy"),
            ", reads Spicy ✓"
        );
        assert!(tone_kept_note("A calm walk helps.", "Spicy").is_empty());
    }

    /// X refuses repeat text without saying much. The hint rides along with
    /// the failure so the fix is in the same sentence.
    #[test]
    fn failures_that_look_like_x_refusal_get_the_retry_hint() {
        let hint = publish_failure_hint("OpenCLI replied: Duplicate content detected");
        assert!(hint.contains("change a few words"), "{hint}");
        assert!(publish_failure_hint("Rate limit exceeded").contains("wait a minute"));
        assert!(
            publish_failure_hint("Connection refused").is_empty(),
            "a plain network error needs no anti-spam lecture"
        );
    }
}
