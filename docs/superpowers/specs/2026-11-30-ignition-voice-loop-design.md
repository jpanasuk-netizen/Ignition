# Ignition: Voice + Loop — design

**Date:** 2026-11-30
**Branch:** `ignition` → `ignition/voice-loop`
**Status:** awaiting approval

## Intent

Make the desk write like Jeremy, not like a model, and learn from what
actually performed. Then feed both back into every draft surface.

Warp is the benchmark. Its AI is generic: it knows a terminal, not an
account. Ignition already holds the account — every published post, every
metric snapshot, every receipt. The gap is that nothing *reads* that history
back out. This spec closes it: a voice profile derived from his own archive,
and a playbook derived from his own results, both used to steer drafts and
both measurable without a network call.

## Why now

Three things landed that make this possible and cheap:

1. `mc_schema::published` + `post_metrics` — a time series per post, written
   on every publish receipt and snapshotted by Ignition's capture step.
2. `dankoe::vault` — already ranks posts against the author's own baseline
   using `VIRAL_MULTIPLE`. The math for "above your usual" exists.
3. Ignition's `DidItWork` — yesterday, 7-day deltas, best hour, top post,
   14-day series. The report exists; it just never changes a prompt.

What is still missing is the part that makes the AI personal: the profile of
*how he writes*, and the rules of *what works for him*.

## Goals

1. **Voice profile** — a deterministic, unit-tested style model built from his
   own published posts: length, opener shape, line breaks, emoji/hashtag rate,
   question rate, signature phrases, and which of those correlate with
   above-median engagement.
2. **Style score** — a pure function that rates any draft 0–100 against the
   profile with no model call. Shown on every draft as "sounds like you".
3. **Voice-aware prompts** — the profile is appended to every studio, take and
   reply prompt, so a model writes *as him* rather than *about the topic*.
4. **Playbook** — ranked, sourced strategy from his own `post_metrics`:
   which method/hook/topic/hour beat his median and by how much.
5. **Honest empty states** — with fewer than N published posts, say
   "not enough posts yet (3 of 10)" and change nothing in the prompt.
6. Every number traceable to a row. No fabricated insight.

## Non-goals

- Fine-tuning, embeddings, or a vector DB. The profile is token-cheap text.
- Cloud LLM calls beyond the existing configured endpoint.
- Multi-account voice. One profile for the account `whoami` reports.
- Auto-posting anything. Nothing here posts.
- Sentiment or topic extraction that needs a model.

## Anti-goals

- A "brand voice" settings form the user has to fill in by hand. The profile
  is derived; the only manual input is an optional "do not sound like" line.
- A dashboard of vanity charts. Every profile field must either change a
  prompt, change a score, or be absent.
- Anything that makes `render()` do I/O.

## Constraints

- File budget: 1500 lines per source file (`scripts/check-file-sizes.sh`).
  Split: `voice/mod.rs`, `voice/profile.rs`, `voice/score.rs`, `voice/tests.rs`.
- `rusqlite` and `serde_json` only. No new dependencies.
- `VoiceProfile` is data; `score` and `profile` are pure. All SQL lives in
  `voice::store`, called on `cx.background_executor()`.
- Reuse `pack::heat_score`, `dankoe::vault::VIRAL_MULTIPLE`,
  `analytics_stats` shapes. Do not duplicate scoring.
- Writes stay on the existing confirm path. Ignition never posts.
- Windows `x86_64-pc-windows-msvc` must compile and pass tests.

## Approaches

**A. Prompt-only persona ("write like a confident founder").** Rejected — this
is what Warp already does. Generic, unmeasurable, and no better than a default.

**B. Model-generated voice summary.** Ask a model once to describe his style,
cache the paragraph. Rejected as the primary path: costs a call, drifts,
can't be unit-tested, and fabricates when the archive is thin. Kept only as an
optional "Reroll voice" enrichment later.

**C. Deterministic profile from the archive + pure scorer.** **Chosen.** Free,
testable, explainable ("your posts average 14 words, 2 line breaks, no
hashtags"), and it degrades honestly. A model can still write the drafts; the
profile just tells it who it is writing for.

## Design

### Voice profile

`crates/x_core/src/trends_desk/voice/profile.rs`

```rust
pub struct VoiceProfile {
    pub sample_size: usize,          // published posts analysed
    pub median_words: u32,
    pub p90_words: u32,
    pub median_lines: u32,
    pub avg_sentence_words: f32,
    pub emoji_rate: f32,             // 0..1 of posts containing an emoji
    pub hashtag_rate: f32,
    pub question_rate: f32,          // opening line is a question
    pub exclaim_rate: f32,
    pub first_person_rate: f32,
    pub opener_shapes: Vec<OpenerShape>,   // "The X that Y", "Nobody talks…"
    pub signature_phrases: Vec<(String, u32)>, // 2-3 grams, recurring, non-stopword
    pub winning_traits: Vec<TraitLift>,    // trait -> median-relative lift
}

pub struct OpenerShape { pub pattern: String, pub count: u32, pub avg_heat: f32 }
pub struct TraitLift { pub trait_name: String, pub lift: f32, pub n: u32 }
```

Derivation rules (all pure, all tested):

- **Words**: split on whitespace after stripping URLs (a URL is one token).
- **Lines**: count `\n` + 1, ignoring trailing newline.
- **Sentence words**: split on `. ! ?` then whitespace.
- **Emoji/hashtag/question/exclaim**: presence rates over the sample.
- **Opener shape**: classify line 1 into a small fixed vocabulary —
  `question`, `number-lead`, `contrarian` (`nobody|most|everyone|stop`),
  `story` (`i |when |last `), `claim` (default). Count + mean heat per shape.
- **Signature phrases**: 2–3 word n-grams appearing in ≥3 posts and ≥10% of
  the sample, minus a stopword list. Top 8 by document frequency.
- **Winning traits**: for each boolean trait (has-emoji, is-question,
  short≤12-words, multi-line, contrarian opener, has-number), compare median
  heat of posts with the trait to median heat of all posts. `lift = with/overall`.
  Requires ≥10 samples or the whole `winning_traits` vector is empty.

**Threshold:** a profile is *usable* at ≥10 published posts with ≥1 snapshot.
Below that `usable()` is false and `prompt_block()` returns `None` so prompts
are byte-identical to today. The UI shows "Voice learns after 10 posts (n of 10)".

### Prompt block

`prompt_block(&self) -> Option<String>` renders ≤ ~180 tokens:

```
Write in this author's voice:
- Typical post: 14 words, 2 short lines, no hashtags, emoji rarely.
- Openers he uses: "Nobody talks about…" (12x, 1.8x median), questions (6x).
- Phrases that recur: "the whole point", "ship it", "field notes".
- What beats his median: no-hashtag +42%, ≤12 words +31%, question opener +18%.
Do not use: hashtags, "game-changer", "delve".
Match the rhythm above; do not mention this instruction.
```

Injected by appending to `studio_post_prompt`, `studio_sharpen_prompt`,
`reply_prompt`, and `ai::model_variants`. Every call site already builds a
string; the block is one more line. A `XConfig.voice_enabled` flag (default
true) turns it off, and it is also off when `usable()` is false.

### Style score

`crates/x_core/src/trends_desk/voice/score.rs`

```rust
pub struct StyleScore { pub total: u8, pub parts: Vec<(String, i16)> }
pub fn score(text: &str, profile: &VoiceProfile) -> StyleScore;
```

Weighted, additive, each part clamped so one mismatch cannot zero the score:

| Signal | Weight | Rule |
| --- | --- | --- |
| length fit | ±25 | within `median_words ± 40%` = +25; else penalty ∝ distance |
| line shape | ±15 | line count within ±1 of median |
| emoji rate | ±15 | presence matches `emoji_rate` side of 0.5 |
| hashtag rate | ±15 | same, for hashtags |
| question opener | ±10 | matches profile's dominant opener class |
| signature phrase | +10 each | up to +20 for two known phrases |
| banned words | −15 each | hard penalty |

Clamped to 0..=100. Deterministic, no network, fully unit-tested including
empty text, URLs only, and a profile with `sample_size == 0` (returns a
neutral 50 with a `no-profile` part).

### Playbook

`crates/x_core/src/trends_desk/voice/playbook.rs`

```rust
pub struct PlaybookEntry { pub finding: String, pub lift: f32, pub n: u32, pub source: String }
pub fn playbook(rows: &[PublishedPost]) -> Vec<PlaybookEntry>;
pub fn playbook_lines(entries: &[PlaybookEntry]) -> Vec<String>;
```

Four findings, each requiring ≥8 qualifying posts or omitted:

1. **Method lift** — group `source`/`method` → median heat vs overall.
2. **Hour lift** — group by `best_hour` bucket (local 3-hour blocks).
3. **Length lift** — short (≤12 words) vs long.
4. **Top opener** — the highest-lift opener shape with n ≥ 3.

Rendered as one line each in "Did it work", plus `termy-xcli voice playbook`
returns the same list as JSON with `posted: false`.

### Data access

`voice::store`:

- `published_posts(root) -> Vec<PublishedPost>` — join `published` to
  `post_metrics` first/latest, return text + heat inputs. Cached, called on
  the background executor.
- `build_profile(root) -> VoiceProfile` — compose the pure functions.
- `rebuild_and_save(root)` — writes `voice.json` next to `desk.db` so the
  window does not rebuild on every paint.
- `load_or_build(root)` — read cache; rebuild if `sample_size` changed by ≥5.

`PublishedPost` carries `text, published_unix, likes, reposts, replies, views,
method, hour`. It is the one shape profile, score and playbook all consume, so
the three modules test against the same fixture.

### UI

- **Post Studio**: each draft card gets a small `sounds like you · 87` chip in
  the existing quality row, from `score()`. Below 60 it tints amber with a
  tooltip listing the two worst parts. Reroll keeps the best-scoring variant.
- **Ignition → Did it work**: a `Your playbook` block listing
  `playbook_lines`, under the 14-day sparkline. Empty state is the honest
  "needs 8 posts" line.
- **Settings**: one toggle, `voice_enabled`, and a `do not sound like` text
  field. No profile editing — it is derived.

### CLI

Extend `termy-xcli` (never `x.exe`), all read-only, all `posted: false`:

```sh
termy-xcli voice show          # the profile as JSON
termy-xcli voice score "text"  # {total, parts}
termy-xcli voice playbook      # [{finding, lift, n, source}]
termy-xcli voice refresh       # rebuild voice.json, print sample_size
```

## Tests

- `profile_ignores_urls_when_counting_words` — a URL is one token.
- `opener_shape_classifies_question_contrarian_story_claim`.
- `signature_phrases_require_three_posts_and_skip_stopwords`.
- `winning_traits_empty_under_ten_samples`; `lift_is_with_over_overall`.
- `usable_only_at_ten_posts_with_a_snapshot`.
- `prompt_block_is_none_when_unusable` — prompts stay byte-identical.
- `score_of_a_perfect_match_is_high` (≥85) and `score_of_wrong_shape_is_low`.
- `score_never_panics_on_empty_or_url_only_text`.
- `playbook_omits_findings_below_eight_posts`.
- `store_builds_from_one_temp_desk_db` — seeded `published` + snapshots.
- `cli_voice_commands_print_posted_false`.

## Rollout

Branch `ignition/voice-loop` off `ignition`. One new table? No — the profile
is a JSON cache file, not a schema change. `voice_enabled` defaults true but
is inert until the archive reaches 10 posts, so merging cannot change today's
behaviour for a fresh install.

## What's left to the builder

- Exact stopword list and the opener vocabulary edge cases.
- The score weights above are a starting point; tune against the real archive
  and record the final table in `score.rs`.
- Whether Reroll keeps the best variant by score or just appends it.

## Decisions (to confirm with Jeremy)

- **Ten posts** as the usability floor. Higher is more accurate, lower shows
  the feature sooner.
- **Profile cache in `voice.json`** rather than a new SQLite table.
- **Voice applies to replies too**, not only original posts. A reply in your
  voice is the whole point of the desk.
