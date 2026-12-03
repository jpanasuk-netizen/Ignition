//! Loading the author's voice and playbook for the desk.
//!
//! Both are derived from `desk.db`, so they are built on the background
//! executor and cached on the desk; `render()` never touches SQL.

use std::path::Path;

use termy_x::trends_desk::{PlaybookEntry, VoiceProfile};

/// Everything the voice UI needs, built in one background pass.
#[derive(Debug, Clone, Default)]
pub(crate) struct VoiceCache {
    pub profile: VoiceProfile,
    pub playbook: Vec<PlaybookEntry>,
}

/// Build the cache. Intended to run on `cx.background_executor()`.
pub(crate) fn load(root: &Path) -> VoiceCache {
    VoiceCache {
        profile: termy_x::trends_desk::voice::load_or_build(root),
        playbook: termy_x::trends_desk::playbook(&termy_x::trends_desk::published_posts(root)),
    }
}
