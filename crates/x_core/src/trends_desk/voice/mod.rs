//! Ignition voice: write like the author, from the author's own archive.
//!
//! `profile` derives a deterministic style model from published posts;
//! `score` rates any draft against it; `playbook` reads strategy out of the
//! metric series. Nothing here calls a model or posts.

pub mod playbook;
pub mod profile;
pub mod score;
pub mod store;

pub use playbook::{PlaybookEntry, playbook, playbook_lines};
pub use profile::{
    MIN_SAMPLE, OpenerClass, OpenerShape, PublishedPost, TraitLift, VoiceGuard, VoiceProfile,
    active_voice_block, bind_voice, build_profile, classify_opener, lift_for, with_active_voice,
    with_voice, word_tokens,
};
pub use score::{StyleScore, score};
pub use store::{load_or_build, published_posts, rebuild_and_save};

#[cfg(test)]
mod tests;
