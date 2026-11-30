//! Reading `desk.db` into a `VoiceProfile`. The only I/O in this module.
//!
//! Callers run these on a background executor; nothing here runs in render.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::profile::{PublishedPost, VoiceProfile, build_profile};
use crate::trends_desk::mc_schema;

/// The profile cache file, next to `desk.db`.
pub const VOICE_FILE: &str = "voice.json";

/// Rebuild only when the sample moved by this much since the cache was written.
const REBUILD_STEP: usize = 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Cached {
    sample_size: usize,
    profile: VoiceProfile,
}

/// Every published post joined to its latest reading, newest first.
pub fn published_posts(root: &Path) -> Vec<PublishedPost> {
    let mut out = Vec::new();
    for (card_id, _url, text, _account) in mc_schema::published_since(root, 0) {
        let (likes, reposts, replies, views) =
            latest_snapshot(root, &card_id).unwrap_or((0, 0, 0, 0));
        let published_unix = published_unix(root, &card_id).unwrap_or(0);
        let (_, hour, _) = crate::trends_desk::domain::chicago_stamp(published_unix);
        out.push(PublishedPost {
            text,
            published_unix,
            likes: likes.max(0) as u64,
            reposts: reposts.max(0) as u64,
            replies: replies.max(0) as u64,
            views: views.max(0) as u64,
            method: "auto".to_string(),
            hour: hour as u8,
        });
    }
    out
}

/// The newest `post_metrics` reading for a post: (likes, reposts, replies, views).
/// Published posts are measured by snapshots, not by the `posts` table.
fn latest_snapshot(root: &Path, card_id: &str) -> Option<(i64, i64, i64, i64)> {
    let conn = rusqlite::Connection::open(root.join("desk.db")).ok()?;
    conn.query_row(
        "SELECT likes, reposts, replies, views FROM post_metrics
         WHERE card_id = ?1 ORDER BY captured_unix DESC, id DESC LIMIT 1",
        rusqlite::params![card_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )
    .ok()
}

/// The publish time for a card, from the `published` table.
fn published_unix(root: &Path, card_id: &str) -> Option<i64> {
    let conn = rusqlite::Connection::open(root.join("desk.db")).ok()?;
    conn.query_row(
        "SELECT published_unix FROM published WHERE card_id = ?1",
        rusqlite::params![card_id],
        |row| row.get::<_, i64>(0),
    )
    .ok()
}

fn voice_path(root: &Path) -> PathBuf {
    root.join(VOICE_FILE)
}

fn read_cache(root: &Path) -> Option<Cached> {
    let body = std::fs::read_to_string(voice_path(root)).ok()?;
    serde_json::from_str(&body).ok()
}

/// The cached profile, or a fresh build when the archive moved. A corrupt
/// cache rebuilds silently; it never panics.
pub fn load_or_build(root: &Path) -> VoiceProfile {
    let posts = published_posts(root);
    if let Some(cached) = read_cache(root) {
        let delta = posts.len().abs_diff(cached.sample_size);
        if delta < REBUILD_STEP {
            return cached.profile;
        }
    }
    let profile = build_profile(&posts);
    let _ = write_cache(root, &profile);
    profile
}

/// Rebuild and persist, returning the sample size used.
pub fn rebuild_and_save(root: &Path) -> std::io::Result<usize> {
    let posts = published_posts(root);
    let profile = build_profile(&posts);
    write_cache(root, &profile)?;
    Ok(profile.sample_size)
}

/// Atomic write: temp file then rename, so a crash cannot leave half a JSON.
fn write_cache(root: &Path, profile: &VoiceProfile) -> std::io::Result<()> {
    let _ = std::fs::create_dir_all(root);
    let cached = Cached {
        sample_size: profile.sample_size,
        profile: profile.clone(),
    };
    let body = serde_json::to_string_pretty(&cached).unwrap_or_else(|_| "{}".to_string());
    let target = voice_path(root);
    let temp = target.with_extension("json.tmp");
    {
        let mut file = std::fs::File::create(&temp)?;
        file.write_all(body.as_bytes())?;
        file.sync_all()?;
    }
    std::fs::rename(&temp, &target)
}
