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
