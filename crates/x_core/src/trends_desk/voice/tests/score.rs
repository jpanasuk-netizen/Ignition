//! Score and playbook tests. Pure; no database, no network.

use super::profile::{post, sample};
use crate::trends_desk::voice::playbook::playbook_empty_line;
use crate::trends_desk::voice::score::worst_parts;
use crate::trends_desk::voice::*;

#[test]
fn studio_prompt_is_byte_identical_without_a_voice() {
    use crate::trends_desk::post_studio::{
        StudioRequest, studio_post_prompt, studio_post_prompt_voiced,
    };
    let req = StudioRequest::default();
    let plain = studio_post_prompt(&req);
    let voiced = studio_post_prompt_voiced(&req, &VoiceProfile::empty());
    assert_eq!(plain, voiced, "a fresh install must not change the prompt");
}

#[test]
fn score_of_a_perfect_match_is_high() {
    let profile = build_profile(&sample("ship it\n\nfield notes from the week", 500));
    let got = score("ship it\n\nfield notes from the week", &profile);
    assert!(got.total >= 85, "got {} {:?}", got.total, got.parts);
}

#[test]
fn score_of_wrong_shape_is_low() {
    let profile = build_profile(&sample("short", 100));
    let got = score(
        "a much longer #post with #hashtags and a totally different rhythm that goes on and on and on and on and on and on and on",
        &profile,
    );
    assert!(got.total < 60, "got {} {:?}", got.total, got.parts);
}

#[test]
fn score_never_panics_on_empty_or_url_only_text() {
    let profile = VoiceProfile::empty();
    assert_eq!(score("", &profile).total, 50);
    assert_eq!(score("   ", &profile).total, 50);
    assert_eq!(score("https://x.com/i/status/1", &profile).total, 50);
}

#[test]
fn worst_parts_lists_only_negatives() {
    let profile = build_profile(&sample("short", 100));
    let got = score(
        "#hashtag long long long long long long long long long long long long",
        &profile,
    );
    let worst = worst_parts(&got);
    assert!(worst.iter().all(|(_, delta)| *delta < 0));
}

#[test]
fn playbook_omits_findings_below_eight_posts() {
    let posts: Vec<_> = (0..5).map(|n| post("short", 100 + n)).collect();
    assert!(playbook(&posts).is_empty());
}

#[test]
fn playbook_finds_a_length_lift_with_enough_posts() {
    let mut posts: Vec<_> = (0..8).map(|_| post("three words here", 100)).collect();
    posts.extend((0..8).map(|_| {
        post(
            "a longer post that keeps going with many more words than the short one",
            900,
        )
    }));
    let entries = playbook(&posts);
    assert!(
        entries
            .iter()
            .any(|entry| entry.finding.contains("long") && entry.lift > 1.5),
        "got {entries:?}"
    );
}

#[test]
fn playbook_lines_read_as_sentences() {
    let entry = PlaybookEntry {
        finding: "long posts".into(),
        lift: 1.84,
        n: 16,
        source: "length".into(),
    };
    let lines = playbook_lines(&[entry]);
    assert_eq!(lines[0], "long posts beat your median by 1.8x (n=16)");
}

#[test]
fn playbook_empty_line_names_the_threshold() {
    let line = playbook_empty_line(3);
    assert!(line.contains("8"));
    assert!(line.contains("3 of 8"));
}
