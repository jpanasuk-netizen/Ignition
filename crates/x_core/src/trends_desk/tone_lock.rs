//! Tone lock: what each tone promises, the rule that holds a draft to it,
//! and a plain read of whether the words landed there.
//!
//! The chips said Funny or Spicy, but nothing confirmed it. Write only told
//! the model "in a Spicy voice", and nothing on screen said which tone a
//! draft was being written in or whether it came back that way. This module
//! is the one place that answers "is this going to be funny?" before (the
//! promise under the chips), during (the drafting line) and after (the read).
//!
//! Pure text in, text out. No IO, no network, and nothing here posts. The
//! read is a check of the words, not a forecast of how a post will do.

use super::growth::word_count;
use super::pack::{TakeTone, panel_tone_name};

/// The tones Write offers, in chip order.
pub const STUDIO_TONES: [&str; 5] = ["Smart", "Spicy", "Funny", "Question", "Supportive"];

/// Write's default when nothing is picked. Replies default elsewhere.
fn kind(tone: &str) -> TakeTone {
    if tone.trim().is_empty() {
        TakeTone::Data
    } else {
        TakeTone::parse(tone)
    }
}

/// The name the chips show: Data is Smart, an empty tone is Smart.
pub fn tone_name(tone: &str) -> &'static str {
    panel_tone_name(kind(tone))
}

/// True when two tone strings name the same chip ("smart" and "Data" do).
pub fn same_tone(left: &str, right: &str) -> bool {
    kind(left) == kind(right)
}

/// What the tone promises, in a few words. Shown under the chips and in the
/// pink box while a take drafts, so the pick is confirmed before anything runs.
pub fn tone_promise(tone: &str) -> &'static str {
    match kind(tone) {
        TakeTone::Data => "the non-obvious insight: a mechanism, an example, or a sharp contrast",
        TakeTone::Spicy => "a side people will argue with: bold, specific, never cruel",
        TakeTone::Funny => "a real joke: a twist, irony, or an absurd-but-true comparison",
        TakeTone::Question => "one sharp question people answer from experience",
        TakeTone::Supportive => "warm and specific: it names exactly what is good",
        TakeTone::Hype => "real energy tied to one real detail",
        TakeTone::Contrarian => "the disagreement first, with a reason anyone can test",
    }
}

/// The confirmation under Write's tone chips.
pub fn tone_lock_line(tone: &str) -> String {
    format!(
        "{} locked: every draft aims for {}.",
        tone_name(tone),
        tone_promise(tone)
    )
}

/// The pink box line while a take drafts. Replaces a bare "Drafting…".
pub fn drafting_take_line(tone: &str) -> String {
    format!(
        "Drafting a {} take: {}…",
        tone_name(tone),
        tone_promise(tone)
    )
}

/// The rule an original post is held to. Replies keep their own per-post
/// instruction; this one is written for a post that stands alone.
pub fn post_tone_contract(tone: &str) -> &'static str {
    match kind(tone) {
        TakeTone::Funny => {
            "Funny means each post is genuinely funny about this topic: a specific punchline, an ironic reversal, an absurd-but-true comparison, or dry observational wit, with the laugh landing on the last line. A smart post with a pun is not funny. No 'lol', no emoji spam, no puns for their own sake, no punching down."
        }
        TakeTone::Spicy => {
            "Spicy means each post takes one clear, defensible side that many people in this niche would push back on. State it flatly in line 1 with no hedging (no 'maybe', 'I think', 'arguably', 'kind of'). Name the exact belief or habit you are against. Bold, not cruel: attack ideas, never people."
        }
        TakeTone::Data => {
            "Smart means each post teaches one non-obvious thing: a mechanism, a concrete example, a sourceable fact, or a sharp before/after contrast. No vague commentary, no buzzwords, and no invented numbers. Worth a bookmark."
        }
        TakeTone::Question => {
            "Question means each post is one specific, open question under 15 words that practitioners answer from experience. No 'thoughts?', no yes/no questions, no engagement bait."
        }
        TakeTone::Supportive => {
            "Supportive means each post is warm and specific: it names exactly what is good, or who it helps, in plain words. No generic praise ('so true', 'love this', 'great point')."
        }
        TakeTone::Hype => {
            "Hype means each post carries real momentum tied to one concrete detail. No empty superlatives and no stacked exclamation points."
        }
        TakeTone::Contrarian => {
            "Contrarian means each post leads with the disagreement in line 1 and gives one specific reason anyone can test."
        }
    }
}

/// The tone block every Write prompt carries: the contract plus a self-check,
/// so an option that misses the tone is rewritten before it reaches the box.
pub fn tone_rule_block(tone: &str) -> String {
    let name = tone_name(tone);
    format!(
        "TONE LOCK ({name}): {} Before answering, check each post against the {name} rule and rewrite any that miss it.\n",
        post_tone_contract(tone)
    )
}

/// One thing the read looked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToneSignal {
    pub label: &'static str,
    pub hit: bool,
    /// The repair when it missed, with what was found where that helps.
    pub fix: String,
}

impl ToneSignal {
    fn new(label: &'static str, hit: bool, fix: impl Into<String>) -> Self {
        Self {
            label,
            hit,
            fix: fix.into(),
        }
    }
}

/// Whether a draft reads like the tone it was asked for. A check of the
/// words on the page, not a prediction of likes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToneRead {
    pub tone: &'static str,
    pub signals: Vec<ToneSignal>,
}

impl ToneRead {
    pub fn landed(&self) -> bool {
        !self.signals.is_empty() && self.signals.iter().all(|signal| signal.hit)
    }

    pub fn hits(&self) -> usize {
        self.signals.iter().filter(|signal| signal.hit).count()
    }

    /// The tone check line for the coach box and the pink box.
    pub fn line(&self) -> String {
        let marks = self
            .signals
            .iter()
            .map(|signal| format!("{} {}", signal.label, if signal.hit { "✓" } else { "✗" }))
            .collect::<Vec<_>>()
            .join(" · ");
        if self.landed() {
            return format!("Tone check: {} ✓ {marks}", self.tone);
        }
        // Every miss gets its repair: the concrete ones ("cut \"lol\"") are
        // the fastest to act on, so none may hide behind the first miss.
        let fix = self
            .signals
            .iter()
            .filter(|signal| !signal.hit && !signal.fix.is_empty())
            .map(|signal| signal.fix.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        format!(
            "Tone check: not clearly {} yet ({} of {}). {marks}. Fix: {fix}",
            self.tone,
            self.hits(),
            self.signals.len()
        )
    }

    /// The short mark for a variant tab: "✓" when it landed.
    pub fn mark(&self) -> &'static str {
        if self.landed() { " ✓" } else { "" }
    }
}

const SIDE_MARKERS: [&str; 40] = [
    "wrong",
    "overrated",
    "underrated",
    "myth",
    "stop ",
    "quit ",
    "nobody",
    "no one",
    "isn't",
    "aren't",
    "is not",
    "are not",
    "doesn't",
    "don't",
    "won't",
    "never",
    "dead",
    "lie",
    "backwards",
    "unpopular",
    "hot take",
    "the truth",
    "truth is",
    "most people",
    "you're not",
    "trap",
    "scam",
    "worst",
    "should",
    "must",
    "need to",
    "waste",
    "bad advice",
    "fake",
    "broken",
    "the real reason",
    "actually",
    "not because",
    "instead",
    "pretend",
];

const HEDGES: [&str; 18] = [
    "maybe",
    "perhaps",
    "i think",
    "i feel like",
    "i feel",
    "arguably",
    "kind of",
    "sort of",
    "might be",
    "could be",
    "in my opinion",
    "imo",
    "imho",
    "just my",
    "not sure",
    "possibly",
    "i guess",
    "probably",
];

const LAUGH_TRACK: [&str; 7] = [
    "lol",
    "lmao",
    "haha",
    "pun intended",
    "just kidding",
    "😂",
    "🤣",
];

const TURN_MARKERS: [&str; 20] = [
    "but ",
    "turns out",
    "meanwhile",
    "plot twist",
    "apparently",
    "somehow",
    "except",
    "until ",
    "and then",
    "nobody:",
    "me:",
    "pov",
    "imagine",
    "instead",
    "technically",
    "allegedly",
    "said no one",
    " vs ",
    "...",
    "…",
];

const DETAIL_MARKERS: [&str; 18] = [
    "because",
    "which means",
    "so that",
    "->",
    "→",
    "instead of",
    "the reason",
    "here's why",
    "the trick",
    "the fix",
    "the cost",
    "the catch",
    "in practice",
    "for example",
    " vs ",
    ", not ",
    "1.",
    "\n- ",
];

const FILLER: [&str; 16] = [
    "game-changer",
    "game changer",
    "delve",
    "unlock",
    "landscape",
    "elevate",
    "in today's world",
    "leverage",
    "synergy",
    "revolutionize",
    "cutting-edge",
    "harness the power",
    "it's important to note",
    "ever-evolving",
    "seamless",
    "in conclusion",
];

const GENERIC_PRAISE: [&str; 12] = [
    "so true",
    "great point",
    "love this",
    "well said",
    "this is gold",
    "couldn't agree more",
    "100%",
    "facts",
    "nailed it",
    "spot on",
    "great post",
    "this!",
];

const YES_NO_STARTS: [&str; 15] = [
    "is", "are", "do", "does", "did", "can", "could", "will", "would", "should", "have", "has",
    "was", "were", "am",
];

/// Lowercased with curly quotes flattened, padded so word-start markers
/// such as "stop " also match at the very end of the text.
fn folded(text: &str) -> String {
    format!(" {} ", text.to_lowercase().replace(['’', '‘'], "'"))
}

/// The first marker that appears as a whole word or phrase.
fn first_found<'a>(lower: &str, markers: &[&'a str]) -> Option<&'a str> {
    markers
        .iter()
        .copied()
        .find(|marker| contains_phrase(lower, marker))
}

/// Phrase match that will not find "lie" inside "earlier" or "imo" inside
/// "imogen": alphabetic markers need a non-letter on both sides.
fn contains_phrase(lower: &str, marker: &str) -> bool {
    let wordy = marker.chars().next().is_some_and(char::is_alphanumeric)
        && marker.chars().last().is_some_and(char::is_alphanumeric);
    if !wordy {
        return lower.contains(marker);
    }
    lower.match_indices(marker).any(|(start, _)| {
        let before = lower[..start].chars().next_back();
        let after = lower[start + marker.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// Lines and sentences, in order: the beats a reader hits.
fn beats(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut current = String::new();
        for ch in line.chars() {
            current.push(ch);
            if matches!(ch, '.' | '!' | '?' | '…') {
                push_beat(&mut out, &current);
                current.clear();
            }
        }
        push_beat(&mut out, &current);
    }
    out
}

fn push_beat(out: &mut Vec<String>, beat: &str) {
    if word_count(beat) > 0 {
        out.push(beat.trim().to_string());
    }
}

fn punchline_signal(text: &str) -> ToneSignal {
    let beats = beats(text);
    let hit = match beats.as_slice() {
        [] => false,
        [only] => word_count(only) <= 16,
        [.., last] => word_count(last) <= 10,
    };
    ToneSignal::new(
        "setup → punchline",
        hit,
        "end on a short punchline line (10 words or fewer)",
    )
}

fn hedge_signal(lower: &str) -> ToneSignal {
    let found = first_found(lower, &HEDGES);
    ToneSignal::new(
        "no hedging",
        found.is_none(),
        found.map_or_else(String::new, |hedge| {
            format!("cut \"{hedge}\" and say it flat")
        }),
    )
}

fn side_signal(lower: &str, label: &'static str) -> ToneSignal {
    ToneSignal::new(
        label,
        first_found(lower, &SIDE_MARKERS).is_some(),
        "name what you are against, flatly, in line 1",
    )
}

fn question_signals(text: &str) -> Vec<ToneSignal> {
    let trimmed = text.trim_end();
    let marks = trimmed.matches('?').count();
    let one = trimmed.ends_with('?') && marks <= 2;
    let words = word_count(trimmed);
    let asked = beats(trimmed)
        .into_iter()
        .rev()
        .find(|beat| beat.ends_with('?'))
        .unwrap_or_default();
    let first = asked
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .trim_matches(|ch: char| !ch.is_alphanumeric())
        .to_lowercase();
    let open = !asked.is_empty() && !YES_NO_STARTS.contains(&first.as_str());
    vec![
        ToneSignal::new("one question", one, "end on exactly one question mark"),
        ToneSignal::new(
            "under 15 words",
            words <= 15,
            format!("cut it to 15 words or fewer (now {words})"),
        ),
        ToneSignal::new(
            "open-ended",
            open,
            "ask what, how, or which instead of a yes/no question",
        ),
    ]
}

/// Read a draft against a tone. `None` when there is nothing to read.
pub fn tone_read(text: &str, tone: &str) -> Option<ToneRead> {
    let text = text.trim();
    if word_count(text) == 0 {
        return None;
    }
    let lower = folded(text);
    let signals = match kind(tone) {
        TakeTone::Spicy => vec![side_signal(&lower, "takes a side"), hedge_signal(&lower)],
        TakeTone::Contrarian => {
            let first_line = folded(text.lines().next().unwrap_or_default());
            vec![
                side_signal(&first_line, "disagrees in line 1"),
                hedge_signal(&lower),
            ]
        }
        TakeTone::Funny => {
            let track = first_found(&lower, &LAUGH_TRACK);
            let turn = first_found(&lower, &TURN_MARKERS).is_some();
            vec![
                ToneSignal::new(
                    "has a turn",
                    turn || beats(text).len() >= 2,
                    "add the twist: set up one thing, land on another",
                ),
                punchline_signal(text),
                ToneSignal::new(
                    "no laugh track",
                    track.is_none(),
                    track.map_or_else(String::new, |word| {
                        format!("cut \"{word}\" and let the line be the joke")
                    }),
                ),
            ]
        }
        TakeTone::Data => {
            let filler = first_found(&lower, &FILLER);
            let detail = text.chars().any(|ch| ch.is_ascii_digit())
                || first_found(&lower, &DETAIL_MARKERS).is_some();
            vec![
                ToneSignal::new(
                    "concrete detail",
                    detail,
                    "add the mechanism: because, instead of, or one real example",
                ),
                ToneSignal::new(
                    "no filler",
                    filler.is_none(),
                    filler.map_or_else(String::new, |word| format!("cut \"{word}\"")),
                ),
            ]
        }
        TakeTone::Question => question_signals(text),
        TakeTone::Supportive => {
            let opener = folded(
                &text
                    .split_whitespace()
                    .take(4)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            let generic = first_found(&opener, &GENERIC_PRAISE);
            vec![
                ToneSignal::new(
                    "names what is good",
                    word_count(text) >= 8,
                    "say exactly what is good, or who it helps",
                ),
                ToneSignal::new(
                    "no generic praise",
                    generic.is_none(),
                    generic.map_or_else(String::new, |phrase| {
                        format!("open with the specific, not \"{phrase}\"")
                    }),
                ),
            ]
        }
        TakeTone::Hype => {
            let detail = text.chars().any(|ch| ch.is_ascii_digit())
                || first_found(&lower, &DETAIL_MARKERS).is_some();
            let shouts = text.matches('!').count();
            vec![
                ToneSignal::new("real detail", detail, "tie the energy to one real detail"),
                ToneSignal::new(
                    "not shouting",
                    shouts <= 2,
                    format!("drop to one exclamation point (now {shouts})"),
                ),
            ]
        }
    };
    Some(ToneRead {
        tone: tone_name(tone),
        signals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_promises_cover_every_chip() {
        assert_eq!(tone_name(""), "Smart");
        assert_eq!(tone_name("data"), "Smart");
        assert_eq!(tone_name("SPICY"), "Spicy");
        assert_eq!(tone_name("savage"), "Spicy");
        assert_eq!(tone_name("ask"), "Question");
        assert!(same_tone("smart", "Data"));
        assert!(!same_tone("Funny", "Spicy"));
        for tone in STUDIO_TONES {
            assert_eq!(tone_name(tone), tone, "chip label must round-trip");
            assert!(!tone_promise(tone).is_empty());
            assert!(tone_lock_line(tone).starts_with(tone));
            assert!(drafting_take_line(tone).contains(tone));
            assert!(post_tone_contract(tone).starts_with(tone));
        }
        assert!(tone_lock_line("Spicy").contains("argue"));
        assert!(drafting_take_line("Funny").contains("real joke"));
    }

    #[test]
    fn the_rule_block_names_the_tone_and_asks_for_a_self_check() {
        let block = tone_rule_block("funny");
        assert!(block.starts_with("TONE LOCK (Funny):"));
        assert!(block.contains("punchline"));
        assert!(block.contains("check each post against the Funny rule"));
        assert!(tone_rule_block("Spicy").contains("no hedging"));
        assert!(tone_rule_block("").starts_with("TONE LOCK (Smart):"));
    }

    #[test]
    fn spicy_needs_a_side_and_no_hedge() {
        let landed = tone_read(
            "Most productivity advice is wrong.\nYou don't need a system. You need fewer projects.",
            "Spicy",
        )
        .unwrap();
        assert!(landed.landed(), "{landed:?}");
        assert!(landed.line().starts_with("Tone check: Spicy ✓"));

        let hedged = tone_read("I think most productivity advice is wrong.", "Spicy").unwrap();
        assert!(!hedged.landed());
        assert!(
            hedged.line().contains("cut \"i think\""),
            "{}",
            hedged.line()
        );

        let flat = tone_read("Here is a nice morning routine for focus.", "Spicy").unwrap();
        assert!(!flat.landed());
        assert!(flat.line().contains("not clearly Spicy yet (1 of 2)"));
    }

    #[test]
    fn markers_match_whole_words_only() {
        // "lie" is inside "earlier" and "imo" is inside "Imogen": neither counts.
        let read = tone_read("Imogen shipped it earlier than planned.", "Spicy").unwrap();
        assert!(!read.signals[0].hit);
        assert!(read.signals[1].hit);
    }

    #[test]
    fn funny_reads_setup_and_punchline() {
        let joke = tone_read(
            "My code worked on the first try.\nSo I deleted it. Nobody gets to be that lucky.",
            "funny",
        )
        .unwrap();
        assert_eq!(joke.tone, "Funny");
        assert!(joke.landed(), "{joke:?}");

        let one_liner = tone_read("Turns out the meeting could have been a nap.", "Funny").unwrap();
        assert!(one_liner.landed(), "{one_liner:?}");

        let laugh = tone_read("Meetings are a scam lol", "Funny").unwrap();
        assert!(!laugh.landed());
        assert!(laugh.line().contains("cut \"lol\""));

        let lecture = tone_read(
            "Meetings cost more than people think because every attendee pays the same hour, and that hour compounds across the whole team over a quarter",
            "Funny",
        )
        .unwrap();
        assert!(!lecture.landed(), "{lecture:?}");
    }

    #[test]
    fn smart_wants_a_mechanism_and_no_filler() {
        let smart = tone_read(
            "Small prompts beat long ones because the model stops guessing which rule matters.",
            "Smart",
        )
        .unwrap();
        assert!(smart.landed());
        let slop = tone_read("This game-changer will unlock your workflow.", "Smart").unwrap();
        assert!(!slop.landed());
        assert!(slop.line().contains("game-changer"));
    }

    #[test]
    fn question_wants_one_short_open_question() {
        let good = tone_read("What broke first when your team doubled?", "Question").unwrap();
        assert!(good.landed(), "{good:?}");
        let yes_no = tone_read("Do you use AI at work?", "Question").unwrap();
        assert!(!yes_no.landed());
        assert!(yes_no.line().contains("yes/no"));
        let long = tone_read(
            "What is the one thing that you would change about how your entire company runs its weekly planning meetings?",
            "Question",
        )
        .unwrap();
        assert!(!long.landed());
        assert!(long.line().contains("15 words"));
        let statement = tone_read("Planning is overrated.", "Question").unwrap();
        assert!(!statement.landed());
    }

    #[test]
    fn supportive_hype_and_contrarian_have_reads() {
        let warm = tone_read(
            "The retry note under the error saved me an hour today. Small detail, big help.",
            "Supportive",
        )
        .unwrap();
        assert!(warm.landed());
        let generic = tone_read("So true!", "Supportive").unwrap();
        assert!(!generic.landed());

        let hype = tone_read("We shipped 3 features this week!", "Hype").unwrap();
        assert!(hype.landed());
        let shout = tone_read("Huge news!!! Big things!!!", "Hype").unwrap();
        assert!(!shout.landed());

        let against = tone_read(
            "Remote work isn't the problem.\nBad managers are.",
            "Contrarian",
        )
        .unwrap();
        assert!(against.landed());
    }

    #[test]
    fn empty_text_has_no_read_and_marks_are_short() {
        assert!(tone_read("", "Spicy").is_none());
        assert!(tone_read("  \n ", "Funny").is_none());
        let read = tone_read("Stop writing long prompts.", "Spicy").unwrap();
        assert_eq!(read.mark(), " ✓");
        let miss = tone_read("A calm walk helps.", "Spicy").unwrap();
        assert_eq!(miss.mark(), "");
    }
}
