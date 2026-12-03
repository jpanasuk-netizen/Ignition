//! Reply-prompt voice binding. Proves the take path is steered when the
//! archive is usable and untouched when it is not.

use crate::trends_desk::agents::{reply_prompt, reply_prompt_voiced};
use crate::trends_desk::voice::*;

fn usable() -> VoiceProfile {
    let posts: Vec<PublishedPost> = (0..10)
        .map(|n| PublishedPost {
            text: format!("nobody talks about shipping {n}"),
            published_unix: 1_800_000_000,
            likes: 5,
            reposts: 0,
            replies: 1,
            views: 500,
            method: "auto".into(),
            hour: 9,
        })
        .collect();
    build_profile(&posts)
}

#[test]
fn reply_prompt_is_byte_identical_without_a_bound_voice() {
    let plain = reply_prompt("ada", "courts are testing models", "Spicy");
    let voiced = reply_prompt_voiced("ada", "courts are testing models", "Spicy");
    assert_eq!(
        plain, voiced,
        "a fresh install must not change a reply prompt"
    );
}

#[test]
fn reply_prompt_carries_the_voice_when_one_is_bound() {
    let profile = usable();
    assert!(profile.usable());
    let _guard = bind_voice(&profile);
    let voiced = reply_prompt_voiced("ada", "courts are testing models", "Spicy");
    assert!(
        voiced.contains("Write in this author's voice"),
        "got {voiced}"
    );
    assert!(voiced.contains("Do not use"));
}

#[test]
fn a_bound_voice_does_not_leak_past_its_guard() {
    let profile = usable();
    {
        let _guard = bind_voice(&profile);
        assert!(active_voice_block().is_some());
    }
    assert!(
        active_voice_block().is_none(),
        "the binding is scoped to the guard"
    );
}

#[test]
fn binding_an_unusable_profile_is_inert() {
    let _guard = bind_voice(&VoiceProfile::empty());
    assert!(active_voice_block().is_none());
    assert_eq!(
        with_active_voice("base".into()),
        "base",
        "an unusable profile changes nothing"
    );
}
