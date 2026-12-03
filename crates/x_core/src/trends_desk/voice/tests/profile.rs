//! Profile tests. Pure; no database, no network.

use crate::trends_desk::voice::*;

pub(crate) fn post(text: &str, views: u64) -> PublishedPost {
    PublishedPost {
        text: text.into(),
        published_unix: 1_800_000_000,
        likes: 1,
        reposts: 0,
        replies: 1,
        views,
        method: "auto".into(),
        hour: 9,
    }
}

pub(crate) fn sample(text: &str, views: u64) -> Vec<PublishedPost> {
    (0..10).map(|_| post(text, views)).collect()
}

#[test]
fn profile_ignores_urls_when_counting_words() {
    let tokens = word_tokens("ship it https://example.com/a/very/long/path");
    assert_eq!(tokens, vec!["ship", "it"]);
}

#[test]
fn opener_shape_classifies_each_class() {
    assert_eq!(
        classify_opener("Why do teams ship slower?"),
        OpenerClass::Question
    );
    assert_eq!(
        classify_opener("3 things nobody tells you"),
        OpenerClass::NumberLead
    );
    assert_eq!(
        classify_opener("Nobody talks about this"),
        OpenerClass::Contrarian
    );
    assert_eq!(
        classify_opener("I shipped this last week"),
        OpenerClass::Story
    );
    assert_eq!(
        classify_opener("Shipping fast is a skill"),
        OpenerClass::Claim
    );
}

#[test]
fn winning_traits_empty_under_ten_samples() {
    let posts: Vec<_> = (0..9).map(|n| post(&format!("post {n}"), 100)).collect();
    let profile = build_profile(&posts);
    assert!(profile.winning_traits.is_empty(), "no lift under ten posts");
    assert!(!profile.usable(), "and the profile is not usable");
}

#[test]
fn usable_only_at_ten_posts_with_a_snapshot() {
    let posts: Vec<_> = (0..10)
        .map(|n| post(&format!("post {n}"), 100 + n))
        .collect();
    let profile = build_profile(&posts);
    assert_eq!(profile.sample_size, 10);
    assert!(profile.usable());
}

#[test]
fn usable_needs_a_measurement_not_just_posts() {
    let unmeasured = PublishedPost {
        likes: 0,
        reposts: 0,
        replies: 0,
        views: 0,
        ..post("post", 0)
    };
    let posts: Vec<_> = (0..10).map(|_| unmeasured.clone()).collect();
    let profile = build_profile(&posts);
    assert_eq!(profile.sample_size, 10);
    assert_eq!(profile.measured, 0);
    assert!(!profile.usable(), "no reading means no steering");
}

#[test]
fn lift_is_with_over_overall() {
    let all = vec![10.0, 10.0, 20.0, 20.0];
    // Median of all is 15, so a 20.0 post sits at 20/15.
    assert_eq!(lift_for(&[20.0], &all), Some(20.0 / 15.0));
    assert_eq!(lift_for(&[], &all), None);
    assert_eq!(lift_for(&[5.0], &[]), None);
    assert_eq!(lift_for(&[5.0], &[0.0, 0.0]), None, "no divide by zero");
}

#[test]
fn signature_phrases_require_three_posts_and_skip_stopwords() {
    let posts: Vec<_> = (0..6)
        .map(|_| post("field notes from the week", 100))
        .chain((0..4).map(|n| post(&format!("the {n} thing"), 100)))
        .collect();
    let profile = build_profile(&posts);
    let phrases: Vec<&str> = profile
        .signature_phrases
        .iter()
        .map(|(phrase, _)| phrase.as_str())
        .collect();
    assert!(phrases.contains(&"field notes"), "got {phrases:?}");
    assert!(
        !phrases.iter().any(|phrase| phrase.starts_with("the ")),
        "stopwords excluded: {phrases:?}"
    );
}

#[test]
fn prompt_block_is_none_when_unusable() {
    assert!(VoiceProfile::empty().prompt_block().is_none());
    let posts: Vec<_> = (0..9).map(|n| post(&format!("post {n}"), 100)).collect();
    assert!(build_profile(&posts).prompt_block().is_none());
}

#[test]
fn prompt_block_carries_the_shape_when_usable() {
    let profile = build_profile(&sample("nobody talks about shipping", 500));
    let block = profile.prompt_block().expect("usable");
    assert!(block.contains("Write in this author's voice"));
    assert!(block.contains("Do not use"));
    assert!(block.contains("Openers he uses"));
}

#[test]
fn with_voice_is_a_no_op_for_an_unusable_profile() {
    let profile = VoiceProfile::empty();
    assert_eq!(profile.prompt_block(), None);
    assert_eq!(with_voice("base prompt".into(), &profile), "base prompt");
}

#[test]
fn with_voice_appends_the_block_when_usable() {
    let profile = build_profile(&sample("nobody talks about shipping", 500));
    let out = with_voice("base prompt".into(), &profile);
    assert!(out.starts_with("base prompt"));
    assert!(out.contains("Write in this author's voice"));
    assert!(out.contains("Do not use"));
}
