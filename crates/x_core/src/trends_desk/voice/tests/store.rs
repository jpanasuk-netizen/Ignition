//! Store and CLI tests. These touch a temp `desk.db`; no network.

use crate::trends_desk::mc_schema;
use crate::trends_desk::voice::*;

#[test]
fn store_builds_profile_from_one_temp_desk_db() {
    let dir = tempfile::tempdir().unwrap();
    mc_schema::ensure_schema(dir.path()).unwrap();
    for n in 0..12 {
        let id = n.to_string();
        mc_schema::record_published(
            dir.path(),
            &id,
            "me",
            "nobody talks about it",
            "u",
            "auto",
            1_800_000_000 - n,
        );
        mc_schema::snapshot_metrics(
            dir.path(),
            &id,
            "me",
            5,
            0,
            1,
            100 + n as i64,
            0,
            0,
            1_800_000_000,
        );
    }
    let profile = load_or_build(dir.path());
    assert_eq!(profile.sample_size, 12);
    assert!(profile.usable());
    assert_eq!(rebuild_and_save(dir.path()).unwrap(), 12);
}

#[test]
fn store_survives_a_corrupt_cache() {
    let dir = tempfile::tempdir().unwrap();
    mc_schema::ensure_schema(dir.path()).unwrap();
    std::fs::write(dir.path().join(store::VOICE_FILE), "not json").unwrap();
    let profile = load_or_build(dir.path());
    assert_eq!(profile.sample_size, 0, "empty archive, no panic");
}

#[test]
fn voice_show_prints_posted_false() {
    let dir = tempfile::tempdir().unwrap();
    mc_schema::ensure_schema(dir.path()).unwrap();
    let out = crate::trends_desk::voice_json(dir.path());
    assert_eq!(out["posted"], serde_json::json!(false));
    assert!(out["profile"]["sample_size"].is_number());
}

#[test]
fn voice_score_prints_posted_false() {
    let dir = tempfile::tempdir().unwrap();
    mc_schema::ensure_schema(dir.path()).unwrap();
    let out = crate::trends_desk::voice_score_json(dir.path(), "hello world");
    assert_eq!(out["posted"], serde_json::json!(false));
    assert!(out["score"]["total"].is_number());
}

#[test]
fn voice_playbook_prints_posted_false() {
    let dir = tempfile::tempdir().unwrap();
    mc_schema::ensure_schema(dir.path()).unwrap();
    let out = crate::trends_desk::voice_playbook_json(dir.path());
    assert_eq!(out["posted"], serde_json::json!(false));
    assert!(out["playbook"].is_array());
}
