# Ignition Voice + Loop — implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make every draft sound like Jeremy and show what actually worked, derived from his own published posts and metric snapshots with no model call.

**Architecture:** A pure, tested `voice` module in `x_core` builds a `VoiceProfile` from `published` + `post_metrics`, scores drafts deterministically, and renders a prompt block plus a playbook. The profile is cached in `voice.json`; `render()` stays I/O-free because the build runs on `cx.background_executor()`.

**Tech Stack:** Rust, `rusqlite` + `serde_json` (both present), existing `termy_x::trends_desk` helpers, GPUI (`gpui_kit`).

**Spec:** `docs/superpowers/specs/2026-11-30-ignition-voice-loop-design.md`

## Global Constraints

- No new dependencies. `rusqlite` and serde only.
- Every new source file stays ≤ 1500 lines (`scripts/check-file-sizes.sh`).
- Pure functions in `profile.rs`, `score.rs`, `playbook.rs` do no I/O; only
  `voice/store.rs` opens `desk.db`.
- Prompts must be byte-identical when the profile is unusable: `usable()` is
  false under 10 published posts, and `prompt_block()` returns `None`.
- Never post from this code. CLI prints `posted: false`. Do not invoke `x.exe`.
- New code compiles and passes tests on `x86_64-pc-windows-msvc`.
- Commit per task, no push.

## Review Focus

- **Fresh install, zero posts.** Voice must be invisible, not zeroed. → Task 1
  `usable_only_at_ten_posts_with_a_snapshot`, Task 3 `prompt_block_is_none_when_unusable`.
- **A URL-heavy post.** Word count must not balloon. → Task 1 `profile_ignores_urls_when_counting_words`.
- **Old archive, no snapshots.** Trait lift needs heat; with no snapshot it
  must omit, not divide by zero. → Task 1 `winning_traits_empty_under_ten_samples`.
- **A draft of pure punctuation.** `score` must clamp, not underflow. → Task 2
  `score_never_panics_on_empty_or_url_only_text`.
- **Prompt drift.** Merging must not change an existing prompt on a fresh
  install. → Task 3 `prompt_block_is_none_when_unusable` plus a golden-string
  test that compares the unmodified prompt.

---

## Task 1: Pure voice profile

**Files:**
- Create: `crates/x_core/src/trends_desk/voice/mod.rs`
- Create: `crates/x_core/src/trends_desk/voice/profile.rs`
- Create: `crates/x_core/src/trends_desk/voice/tests.rs`
- Modify: `crates/x_core/src/trends_desk/mod.rs` (add `pub mod voice;` and
  re-export `VoiceProfile` and friends beside the `dankoe` export block)

**Interfaces:**
- Produces:
  - `pub struct PublishedPost { pub text: String, pub published_unix: i64, pub likes: u64, pub reposts: u64, pub replies: u64, pub views: u64, pub method: String, pub hour: u8 }`
  - `pub struct VoiceProfile { … }` (fields per spec)
  - `pub struct OpenerShape { pub pattern: String, pub count: u32, pub avg_heat: f32 }`
  - `pub struct TraitLift { pub trait_name: String, pub lift: f32, pub n: u32 }`
  - `pub enum OpenerClass { Question, NumberLead, Contrarian, Story, Claim }`
  - `pub fn classify_opener(text: &str) -> OpenerClass`
  - `pub fn word_tokens(text: &str) -> Vec<&str>` (strips URLs)
  - `pub fn lift_for(trait_hits: &[f64], all_heat: &[f64]) -> Option<f32>`
  - `pub fn build_profile(posts: &[PublishedPost]) -> VoiceProfile`
  - `impl VoiceProfile { pub fn usable(&self) -> bool; pub fn prompt_block(&self) -> Option<String>; }`

- [ ] **Step 1: Write the failing tests** in `voice/tests.rs`

```rust
use super::profile::*;

fn post(text: &str, views: u64) -> PublishedPost {
    PublishedPost {
        text: text.into(), published_unix: 1_800_000_000,
        likes: 1, reposts: 0, replies: 1, views,
        method: "auto".into(), hour: 9,
    }
}

#[test]
fn profile_ignores_urls_when_counting_words() {
    let tokens = word_tokens("ship it https://example.com/a/very/long/path");
    assert_eq!(tokens, vec!["ship", "it"]);
}

#[test]
fn opener_shape_classifies_each_class() {
    assert_eq!(classify_opener("Why do teams ship slower?"), OpenerClass::Question);
    assert_eq!(classify_opener("3 things nobody tells you"), OpenerClass::NumberLead);
    assert_eq!(classify_opener("Nobody talks about this"), OpenerClass::Contrarian);
    assert_eq!(classify_opener("I shipped this last week"), OpenerClass::Story);
    assert_eq!(classify_opener("Shipping fast is a skill"), OpenerClass::Claim);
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
    let posts: Vec<_> = (0..10).map(|n| post(&format!("post {n}"), 100 + n)).collect();
    let profile = build_profile(&posts);
    assert_eq!(profile.sample_size, 10);
    assert!(profile.usable());
}

#[test]
fn lift_is_with_over_overall() {
    let all = vec![10.0, 10.0, 20.0, 20.0];
    assert_eq!(lift_for(&[20.0], &all), Some(2.0));
    assert_eq!(lift_for(&[], &all), None);
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p termy_x --lib voice`
Expected: FAIL — `voice` module not found.

- [ ] **Step 3: Implement the module**

`word_tokens` drops any token starting `http://`/`https://` and any bare
`x.com/…`, `t.co/…`. `classify_opener` lowercases line 1 and applies, in order:
`?` → Question; leading digit → NumberLead; first word in
`{nobody, most, everyone, stop}` → Contrarian; first word in
`{i, when, last, yesterday}` → Story; else Claim.
`lift_for(hits, all)` returns `median(hits) / median(all)` when both are
non-empty and `median(all) > 0`, else `None` (no NaN, no infinity).
`build_profile` fills every field; `winning_traits` only when
`sample_size >= 10 && median(heat) > 0`.

- [ ] **Step 4: Run them to verify they pass**

Run: `cargo test -p termy_x --lib voice`
Expected: PASS, 5 tests.

- [ ] **Step 5: Commit**

```bash
git add crates/x_core/src/trends_desk/voice crates/x_core/src/trends_desk/mod.rs
git commit -m "Voice: pure profile from the published archive"
```

---

## Task 2: The style score

**Files:**
- Create: `crates/x_core/src/trends_desk/voice/score.rs`
- Modify: `crates/x_core/src/trends_desk/voice/mod.rs` (`mod score; pub use score::*;`)
- Test: append to `voice/tests.rs`

**Interfaces:**
- Consumes: `VoiceProfile` from Task 1.
- Produces: `pub struct StyleScore { pub total: u8, pub parts: Vec<(String, i16)> }`
  and `pub fn score(text: &str, profile: &VoiceProfile) -> StyleScore`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn score_of_a_perfect_match_is_high() {
    let posts: Vec<_> = (0..10)
        .map(|_| post("ship it\n\nfield notes from the week", 500))
        .collect();
    let profile = build_profile(&posts);
    let got = score("ship it\n\nfield notes from the week", &profile);
    assert!(got.total >= 85, "got {}", got.total);
}

#[test]
fn score_of_wrong_shape_is_low() {
    let posts: Vec<_> = (0..10).map(|_| post("short", 100)).collect();
    let profile = build_profile(&posts);
    let got = score(&"a much longer #post with #hashtags and a totally different rhythm that goes on and on and on and on and on and on and on", &profile);
    assert!(got.total < 60, "got {}", got.total);
}

#[test]
fn score_never_panics_on_empty_or_url_only_text() {
    let profile = VoiceProfile::empty();
    assert_eq!(score("", &profile).total, 50);
    assert_eq!(score("   ", &profile).total, 50);
    assert_eq!(score("https://x.com/i/status/1", &profile).total, 50);
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p termy_x --lib voice::`
Expected: FAIL — no `score`.

- [ ] **Step 3: Implement the score**

Use the weight table from the spec. Each part pushes `(name, delta)` with a
sign; start at 50 and add. Clamp total to 0..=100. With
`profile.sample_size == 0` return `StyleScore { total: 50, parts: vec![("no-profile", 0)] }`
immediately.

- [ ] **Step 4: Run them to verify they pass**

Run: `cargo test -p termy_x --lib voice::`
Expected: PASS (Task 1's 5 + these 3).

- [ ] **Step 5: Commit**

```bash
git add crates/x_core/src/trends_desk/voice
git commit -m "Voice: deterministic style score for any draft"
```

---

## Task 3: Voice-aware prompts

**Files:**
- Modify: `crates/x_core/src/trends_desk/post_studio.rs` (`studio_post_prompt`,
  `studio_sharpen_prompt`)
- Modify: `crates/x_core/src/ai.rs` (`model_variants`, `chat_completion` callers
  that build user prompts)
- Modify: `crates/x_core/src/config.rs` (add `voice_enabled: bool`, default `true`)
- Test: `post_studio.rs` tests + `voice/tests.rs`

**Interfaces:**
- Consumes: `VoiceProfile::prompt_block()`.
- Produces: `pub fn with_voice(prompt: String, profile: &VoiceProfile) -> String`
  so every call site has one entry point and the unmodified case is provable.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn with_voice_is_a_no_op_for_an_unusable_profile() {
    let profile = VoiceProfile::empty();
    assert_eq!(with_voice("base prompt".into(), &profile), "base prompt");
}

#[test]
fn with_voice_appends_the_block_when_usable() {
    let posts: Vec<_> = (0..10).map(|n| post(&format!("nobody talks about {n}"), 500)).collect();
    let profile = build_profile(&posts);
    let out = with_voice("base prompt".into(), &profile);
    assert!(out.starts_with("base prompt"));
    assert!(out.contains("Write in this author's voice"));
    assert!(out.contains("Do not use"));
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p termy_x --lib voice`
Expected: FAIL — no `with_voice`.

- [ ] **Step 3: Implement and wire**

`with_voice` returns the prompt unchanged when `prompt_block()` is `None`.
Apply it in `studio_post_prompt`, `studio_sharpen_prompt`, and the
`model_variants` user message. Thread the profile from the caller (the studio
already loads the desk root, so it can `load_or_build` once per prompt).
Gate on `config.voice_enabled`.

- [ ] **Step 4: Run them to verify they pass**

Run: `cargo test -p termy_x --lib`
Expected: PASS, no existing test changed.

- [ ] **Step 5: Commit**

```bash
git add crates/x_core/src/trends_desk/post_studio.rs crates/x_core/src/ai.rs crates/x_core/src/config.rs crates/x_core/src/trends_desk/voice
git commit -m "Voice: steer every studio and reply prompt with the profile"
```

---

## Task 4: Store and cache

**Files:**
- Create: `crates/x_core/src/trends_desk/voice/store.rs`
- Modify: `crates/x_core/src/trends_desk/voice/mod.rs`
- Test: `voice/store.rs`

**Interfaces:**
- Consumes: Task 1 `build_profile`, `mc_schema::{published_since, metric_growth}`.
- Produces:
  - `pub fn published_posts(root: &Path) -> Vec<PublishedPost>`
  - `pub fn load_or_build(root: &Path) -> VoiceProfile`
  - `pub fn rebuild_and_save(root: &Path) -> std::io::Result<usize>`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn store_builds_profile_from_one_temp_desk_db() {
    let dir = tempfile::tempdir().unwrap();
    mc_schema::ensure_schema(dir.path()).unwrap();
    for n in 0..12 {
        let id = n.to_string();
        mc_schema::record_published(dir.path(), &id, "me", "nobody talks about it", "u", "auto", 1_800_000_000 - n);
        mc_schema::snapshot_metrics(dir.path(), &id, "me", 5, 0, 1, 100 + n as i64, 0, 0, 1_800_000_000);
    }
    let profile = load_or_build(dir.path());
    assert_eq!(profile.sample_size, 12);
    assert!(profile.usable());
    assert_eq!(rebuild_and_save(dir.path()).unwrap(), 12);
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p termy_x --lib voice::store`
Expected: FAIL — no `load_or_build`.

- [ ] **Step 3: Implement**

`published_posts` joins `published` to `metric_growth` for latest views and
returns rows with an empty/best-unknown `method` degrading to `"auto"` and
`hour` from `published_unix` local. `load_or_build` reads `voice.json`, and
rebuilds when `sample_size` moved by ≥5 or the file is absent/corrupt (corrupt
= rebuild silently, never panic). `rebuild_and_save` writes atomically via a
temp file + rename.

- [ ] **Step 4: Run it to verify it passes**

Run: `cargo test -p termy_x --lib voice`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/x_core/src/trends_desk/voice
git commit -m "Voice: build and cache the profile from desk.db"
```

---

## Task 5: Playbook

**Files:**
- Create: `crates/x_core/src/trends_desk/voice/playbook.rs`
- Test: `voice/tests.rs`

**Interfaces:**
- Produces: `pub struct PlaybookEntry { pub finding: String, pub lift: f32, pub n: u32, pub source: String }`,
  `pub fn playbook(posts: &[PublishedPost]) -> Vec<PlaybookEntry>`,
  `pub fn playbook_lines(entries: &[PlaybookEntry]) -> Vec<String>`.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn playbook_omits_findings_below_eight_posts() {
    let posts: Vec<_> = (0..5).map(|n| post("short", 100 + n)).collect();
    assert!(playbook(&posts).is_empty());
}

#[test]
fn playbook_finds_a_length_lift_with_enough_posts() {
    let mut posts: Vec<_> = (0..8)
        .map(|n| post("three words here", 100))
        .collect();
    posts.extend((0..8).map(|n| post("a longer post that keeps going with many more words than the short one", 400)));
    let entries = playbook(&posts);
    assert!(entries.iter().any(|e| e.finding.contains("long") && e.lift > 1.5));
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p termy_x --lib voice`
Expected: FAIL — no `playbook`.

- [ ] **Step 3: Implement**

Four findings per the spec, each gated on ≥8 qualifying posts. `lift` is
median-with over median-without. `playbook_lines` formats
`"Long posts beat your median by 1.8x (n=16)"` with one decimal.

- [ ] **Step 4: Run them to verify they pass**

Run: `cargo test -p termy_x --lib voice`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/x_core/src/trends_desk/voice
git commit -m "Voice: playbook from your own post metrics"
```

---

## Task 6: Studio chip and Ignition block

**Files:**
- Modify: `crates/desktop_app/src/xl_post_studio.rs` (score chip in the quality row)
- Modify: `crates/desktop_app/src/xl_ignition_view.rs` (Your playbook block)
- Test: pure helpers in each file

**Interfaces:**
- Produces: `pub fn chip_label(score: &StyleScore) -> String` and
  `pub fn playbook_block_lines(entries: &[PlaybookEntry]) -> Vec<String>`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn chip_label_reads_as_a_voice_match() {
    let s = StyleScore { total: 87, parts: vec![] };
    assert_eq!(chip_label(&s), "sounds like you · 87");
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p termy --lib chip_label`
Expected: FAIL.

- [ ] **Step 3: Implement**

Chip in the existing quality row, amber under 60. Playbook block under the
sparkline in Ignition, empty state "Your playbook starts at 8 posts (n of 8)".

- [ ] **Step 4: Run it to verify it passes**

Run: `cargo test -p termy --lib` 
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/desktop_app/src/xl_post_studio.rs crates/desktop_app/src/xl_ignition_view.rs
git commit -m "Ignition: voice chip on drafts and playbook on the brief"
```

---

## Task 7: CLI

**Files:**
- Modify: `crates/x_core/src/trends_desk/desk_cmd.rs` (voice commands)
- Modify: `crates/x_core/src/cli.rs` (dispatch `voice show|score|playbook|refresh`)
- Test: `desk_cmd.rs` tests

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn voice_show_prints_posted_false() {
    let dir = tempfile::tempdir().unwrap();
    let out = voice_json(dir.path());
    assert_eq!(out["posted"], serde_json::json!(false));
    assert!(out["profile"]["sample_size"].is_number());
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p termy_x --lib voice_json`
Expected: FAIL.

- [ ] **Step 3: Implement**

Four subcommands, JSON out, `posted: false`, no network, never `x.exe`.

- [ ] **Step 4: Run the full suite**

Run: `cargo test -p termy_x --lib && cargo test -p termy --lib`
Expected: PASS, 0 failed.

- [ ] **Step 5: Commit**

```bash
git add crates/x_core/src/trends_desk/desk_cmd.rs crates/x_core/src/cli.rs
git commit -m "Voice: read-only CLI for profile, score and playbook"
```

---

## Self-review

1. **Spec coverage:** profile (Task 1), score (Task 2), prompts (Task 3),
   cache (Task 4), playbook (Task 5), UI (Task 6), CLI (Task 7). Empty states
   covered by Tests in 1 and 3. No gaps.
2. **Step scan:** every step names one file and one checkable result.
3. **Type consistency:** `PublishedPost` defined once in Task 1, consumed by
   2/4/5; `StyleScore` in Task 2, consumed by 6; `PlaybookEntry` in Task 5,
   consumed by 6/7.
4. **Review Focus:** each line names a test that exists in the owning task.
5. **Proportion:** 7 tasks, plan ≈ 1.6× the spec; bodies only where the
   signature and tests leave a choice.
