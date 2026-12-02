//! Viral Equation Operator.
//!
//! `right channel x outlier topic + timing x excellent packaging = viral content`.
//!
//! The desk researches, plans, and drafts. The person using it adds the
//! opinion, the story, and the final say. This module never posts, replies,
//! likes, follows, or sends a DM. A number is either measured or it is not
//! used. Guesses live in their own list and never become a flag, an average,
//! or a percent.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const OPERATOR_FILE: &str = "viral_operator.json";

/// The framework's rule of thumb. It is not a number read from an account.
pub const ROI_RULE: &str =
    "Framework rule, not a measured number: 1 or 2 channels carry about 80% of the return.";

pub const EQUATION: &str =
    "right channel x outlier topic + timing x excellent packaging = viral content";

pub const APPROVAL_LINE: &str =
    "Draft only. Nothing here posts, replies, DMs, likes, or follows. You hold the final say.";

pub const SCALE_NOTE: &str = "When you scale, split the work by media type first, then by channel.";

/// Nothing in this module publishes. Callers that need a post go through the
/// existing confirm path in Write, and only after a person asks.
pub const DRAFT_ONLY: bool = true;

pub const OUTLIER_MULTIPLE: f64 = 3.0;
pub const WATCHLIST_TARGET: usize = 10;
pub const PRIMARY_CAP: usize = 2;
pub const CHANNEL_CAP: usize = 8;
pub const WATCH_CAP: usize = 40;
pub const OUTLIER_CAP: usize = 100;
pub const ANGLE_CAP: usize = 30;
pub const TITLE_SLOTS: usize = 5;
pub const HOOK_SLOTS: usize = 3;
pub const IMAGE_WORD_CAP: usize = 5;
pub const TRIGGER_STACK_MIN: usize = 2;
pub const WINNER_VERSIONS: usize = 5;
pub const REVIEW_CAP: usize = 12;

pub const TRIGGER_KEYS: &[(&str, &str)] = &[
    ("novelty", "Novelty"),
    ("self_interest", "Self-interest"),
    ("emotion", "Emotion"),
    ("proof_value", "Proof / value"),
    ("entertainment", "Entertainment"),
];

pub const PRESENTATION_KEYS: &[(&str, &str)] = &[
    ("easy", "Easy to follow"),
    ("no_waste", "Nothing extra"),
    ("mobile", "Built for a phone"),
    ("scrolling", "Works while scrolling"),
    ("sound_off", "Works with the sound off"),
];

pub const CHANNEL_PRESETS: &[(&str, ChannelRole)] = &[
    ("X", ChannelRole::RentedReach),
    ("YouTube", ChannelRole::OwnedTrust),
    ("TikTok", ChannelRole::RentedReach),
    ("Reels", ChannelRole::RentedReach),
    ("Reddit", ChannelRole::RentedReach),
    ("Newsletter", ChannelRole::OwnedTrust),
    ("Blog", ChannelRole::OwnedTrust),
    ("Email", ChannelRole::OwnedTrust),
];

pub const WATCH_PLATFORMS: &[&str] = &["X", "YouTube", "TikTok", "Reddit", "Newsletter"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepInfo {
    pub index: u8,
    pub title: &'static str,
    pub detail: &'static str,
}

pub const STEPS: &[StepInfo] = &[
    StepInfo {
        index: 1,
        title: "Channels",
        detail: "Pick 1 or 2. Map short and long, video and written. Label rented or owned.",
    },
    StepInfo {
        index: 2,
        title: "Outliers",
        detail: "Watch 10 accounts. Flag a post only at 3x that account's usual, with a real link and real numbers.",
    },
    StepInfo {
        index: 3,
        title: "Angles",
        detail: "What only you can say. Build in public or proof. TOF reach, MOF trust, or BOF convert.",
    },
    StepInfo {
        index: 4,
        title: "Packaging",
        detail: "5 titles, one image line of 5 words or fewer, 3 hooks, a promise, a CTA, and 2 or more triggers.",
    },
    StepInfo {
        index: 5,
        title: "Presentation",
        detail: "Easy to follow, no filler, a phone, scrolling, and the sound off.",
    },
    StepInfo {
        index: 6,
        title: "Team",
        detail: "Copy, editing taste, systems, and outlier research: learn or hire.",
    },
    StepInfo {
        index: 7,
        title: "Sunday",
        detail: "Measured posts against the 7-day average. Then 5 new drafts of the winner. Guesses stay separate.",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    #[default]
    Writing,
    Talking,
    OnCamera,
}

impl Strength {
    pub fn label(self) -> &'static str {
        match self {
            Self::Writing => "Writing",
            Self::Talking => "Talking",
            Self::OnCamera => "On camera",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Writing => Self::Talking,
            Self::Talking => Self::OnCamera,
            Self::OnCamera => Self::Writing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TeamMode {
    #[default]
    Solo,
    Team,
}

impl TeamMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Solo => "Solo",
            Self::Team => "Team",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Solo => Self::Team,
            Self::Team => Self::Solo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelRole {
    RentedReach,
    OwnedTrust,
}

impl ChannelRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::RentedReach => "Rented for reach",
            Self::OwnedTrust => "Owned for trust",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::RentedReach => Self::OwnedTrust,
            Self::OwnedTrust => Self::RentedReach,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatKind {
    ShortVideo,
    LongVideo,
    ShortWritten,
    LongWritten,
}

impl FormatKind {
    pub const ALL: [Self; 4] = [
        Self::ShortVideo,
        Self::LongVideo,
        Self::ShortWritten,
        Self::LongWritten,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ShortVideo => "short video",
            Self::LongVideo => "long video",
            Self::ShortWritten => "short written",
            Self::LongWritten => "long written",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FunnelJob {
    #[default]
    TofReach,
    MofTrust,
    BofConvert,
}

impl FunnelJob {
    pub fn label(self) -> &'static str {
        match self {
            Self::TofReach => "TOF reach",
            Self::MofTrust => "MOF trust",
            Self::BofConvert => "BOF convert",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::TofReach => Self::MofTrust,
            Self::MofTrust => Self::BofConvert,
            Self::BofConvert => Self::TofReach,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProofMode {
    #[default]
    BuildInPublic,
    Proof,
}

impl ProofMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::BuildInPublic => "Build in public",
            Self::Proof => "Proof",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::BuildInPublic => Self::Proof,
            Self::Proof => Self::BuildInPublic,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AngleShape {
    #[default]
    HowTo,
    BeginnerGuide,
    StepByStep,
    Other,
}

impl AngleShape {
    pub fn label(self) -> &'static str {
        match self {
            Self::HowTo => "How-to",
            Self::BeginnerGuide => "Beginner guide",
            Self::StepByStep => "Step by step",
            Self::Other => "Other",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::HowTo => Self::BeginnerGuide,
            Self::BeginnerGuide => Self::StepByStep,
            Self::StepByStep => Self::Other,
            Self::Other => Self::HowTo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillKind {
    Copywriting,
    EditingTaste,
    SystemsThinking,
    OutlierResearch,
}

impl SkillKind {
    pub const ALL: [Self; 4] = [
        Self::Copywriting,
        Self::EditingTaste,
        Self::SystemsThinking,
        Self::OutlierResearch,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Copywriting => "Copywriting",
            Self::EditingTaste => "Editing taste",
            Self::SystemsThinking => "Systems thinking",
            Self::OutlierResearch => "Outlier research",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SkillPlan {
    #[default]
    Learn,
    Hire,
    Covered,
}

impl SkillPlan {
    pub fn label(self) -> &'static str {
        match self {
            Self::Learn => "Learn",
            Self::Hire => "Hire",
            Self::Covered => "Covered",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Learn => Self::Hire,
            Self::Hire => Self::Covered,
            Self::Covered => Self::Learn,
        }
    }
}

/// A count that was read, or a count someone guessed. Only `Measured` may
/// drive a flag or an average.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FigureKind {
    Measured,
    Guess,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Figure {
    pub kind: FigureKind,
    pub value: u64,
    #[serde(default)]
    pub source: String,
}

impl Figure {
    pub fn measured(value: u64, source: &str) -> Self {
        Self {
            kind: FigureKind::Measured,
            value,
            source: source.to_string(),
        }
    }

    pub fn as_measured(&self) -> Option<u64> {
        match self.kind {
            FigureKind::Measured => Some(self.value),
            FigureKind::Guess => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub niche: String,
    #[serde(default)]
    pub offer: String,
    /// One specific person, not a demographic.
    #[serde(default)]
    pub audience: String,
    #[serde(default)]
    pub strength: Strength,
    /// Empty until someone types a number of hours.
    #[serde(default)]
    pub hours_per_week: Option<u8>,
    #[serde(default)]
    pub team: TeamMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub platform: String,
    #[serde(default)]
    pub followers: Option<Figure>,
    pub role: ChannelRole,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub formats: Vec<FormatKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchAccount {
    pub handle: String,
    pub platform: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outlier {
    pub id: String,
    pub account: String,
    pub url: String,
    #[serde(default)]
    pub topic: String,
    /// What the post number counts: "views", "engagement", or "typed".
    #[serde(default)]
    pub metric: String,
    #[serde(default)]
    pub post_count: Option<Figure>,
    #[serde(default)]
    pub account_usual: Option<Figure>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutlierRead {
    pub multiple: Option<f64>,
    pub flagged: bool,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicGroup {
    pub topic: String,
    pub count: usize,
    pub urls: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Angle {
    pub id: String,
    pub topic: String,
    #[serde(default)]
    pub only_i: String,
    #[serde(default)]
    pub proof: ProofMode,
    #[serde(default)]
    pub funnel: FunnelJob,
    #[serde(default)]
    pub shape: AngleShape,
}

impl Angle {
    pub fn idea_line(&self, audience: &str) -> String {
        let who = if audience.trim().is_empty() {
            "the one person you write for"
        } else {
            audience.trim()
        };
        let subject = if self.topic.trim().is_empty() {
            self.only_i.trim()
        } else {
            self.topic.trim()
        };
        format!("{} for {who}: {subject}", self.shape.label())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Triggers {
    #[serde(default)]
    pub novelty: bool,
    #[serde(default)]
    pub self_interest: bool,
    #[serde(default)]
    pub emotion: bool,
    #[serde(default)]
    pub proof_value: bool,
    #[serde(default)]
    pub entertainment: bool,
}

impl Triggers {
    pub fn get(&self, key: &str) -> bool {
        match key {
            "novelty" => self.novelty,
            "self_interest" => self.self_interest,
            "emotion" => self.emotion,
            "proof_value" => self.proof_value,
            "entertainment" => self.entertainment,
            _ => false,
        }
    }

    pub fn toggle(&mut self, key: &str) {
        let slot = match key {
            "novelty" => &mut self.novelty,
            "self_interest" => &mut self.self_interest,
            "emotion" => &mut self.emotion,
            "proof_value" => &mut self.proof_value,
            "entertainment" => &mut self.entertainment,
            _ => return,
        };
        *slot = !*slot;
    }

    pub fn stacked(&self) -> usize {
        usize::from(self.novelty)
            + usize::from(self.self_interest)
            + usize::from(self.emotion)
            + usize::from(self.proof_value)
            + usize::from(self.entertainment)
    }

    pub fn ready(&self) -> bool {
        self.stacked() >= TRIGGER_STACK_MIN
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presentation {
    #[serde(default)]
    pub easy: bool,
    #[serde(default)]
    pub no_waste: bool,
    #[serde(default)]
    pub mobile: bool,
    #[serde(default)]
    pub scrolling: bool,
    #[serde(default)]
    pub sound_off: bool,
}

impl Presentation {
    pub fn get(&self, key: &str) -> bool {
        match key {
            "easy" => self.easy,
            "no_waste" => self.no_waste,
            "mobile" => self.mobile,
            "scrolling" => self.scrolling,
            "sound_off" => self.sound_off,
            _ => false,
        }
    }

    pub fn toggle(&mut self, key: &str) {
        let slot = match key {
            "easy" => &mut self.easy,
            "no_waste" => &mut self.no_waste,
            "mobile" => &mut self.mobile,
            "scrolling" => &mut self.scrolling,
            "sound_off" => &mut self.sound_off,
            _ => return,
        };
        *slot = !*slot;
    }

    pub fn ready(&self) -> bool {
        self.easy && self.no_waste && self.mobile && self.scrolling && self.sound_off
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub angle_id: String,
    #[serde(default)]
    pub titles: Vec<String>,
    #[serde(default)]
    pub image_brief: String,
    #[serde(default)]
    pub hooks: Vec<String>,
    #[serde(default)]
    pub promise: String,
    #[serde(default)]
    pub cta: String,
    #[serde(default)]
    pub triggers: Triggers,
    #[serde(default)]
    pub presentation: Presentation,
}

impl Package {
    pub fn is_ready(&self) -> bool {
        self.triggers.ready()
            && self.titles.iter().any(|title| !title.trim().is_empty())
            && self.hooks.iter().any(|hook| !hook.trim().is_empty())
            && image_brief_ok(&self.image_brief)
            && !self.promise.trim().is_empty()
            && !self.cta.trim().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillRow {
    pub kind: SkillKind,
    #[serde(default)]
    pub plan: SkillPlan,
}

/// One day of counts that were actually read. Zeros are real quiet days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayReading {
    pub day: String,
    pub posts: u64,
    pub views: u64,
    pub likes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasuredWeek {
    pub read_on: String,
    pub week_ending: String,
    pub days_read: u32,
    pub posts: u64,
    pub views: u64,
    pub likes: u64,
    /// Mean daily views across the days on file. None when nothing was read.
    pub daily_avg_views: Option<f64>,
    /// Latest day against that average, in percent. None when there is no
    /// average to compare, including an average of 0.
    pub latest_vs_avg_pct: Option<f64>,
    #[serde(default)]
    pub latest_views: Option<u64>,
    #[serde(default)]
    pub best_day: Option<String>,
    #[serde(default)]
    pub best_day_views: Option<u64>,
    #[serde(default)]
    pub best_hour: Option<u8>,
}

impl MeasuredWeek {
    pub fn unread(today: &str) -> Self {
        Self {
            read_on: today.to_string(),
            week_ending: week_ending_sunday(today),
            days_read: 0,
            posts: 0,
            views: 0,
            likes: 0,
            daily_avg_views: None,
            latest_vs_avg_pct: None,
            latest_views: None,
            best_day: None,
            best_day_views: None,
            best_hour: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeeklyReview {
    pub week_ending: String,
    pub measured: MeasuredWeek,
    #[serde(default)]
    pub guesses: Vec<String>,
    /// The person's pick. Not inferred from the measured days.
    #[serde(default)]
    pub winning_topic: String,
    #[serde(default)]
    pub winning_package_id: String,
    /// Drafts. Not results.
    #[serde(default)]
    pub versions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OperatorBoard {
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub channels: Vec<Channel>,
    #[serde(default)]
    pub watchlist: Vec<WatchAccount>,
    #[serde(default)]
    pub outliers: Vec<Outlier>,
    #[serde(default)]
    pub angles: Vec<Angle>,
    #[serde(default)]
    pub packages: Vec<Package>,
    #[serde(default)]
    pub skills: Vec<SkillRow>,
    #[serde(default)]
    pub reviews: Vec<WeeklyReview>,
    /// Steps 1 and 2 were run once by hand.
    #[serde(default)]
    pub hand_run: bool,
    /// The person said the Sunday check can be a button they press.
    /// It still does not post, and it does not run on its own.
    #[serde(default)]
    pub weekly_ok: bool,
    /// The team row was looked at. Learn is a real answer, so the mark is
    /// the look, not a particular plan.
    #[serde(default)]
    pub team_checked: bool,
    #[serde(default)]
    seq: u64,
}

impl Default for OperatorBoard {
    fn default() -> Self {
        let mut board = Self {
            profile: Profile::default(),
            channels: Vec::new(),
            watchlist: Vec::new(),
            outliers: Vec::new(),
            angles: Vec::new(),
            packages: Vec::new(),
            skills: Vec::new(),
            reviews: Vec::new(),
            hand_run: false,
            weekly_ok: false,
            team_checked: false,
            seq: 0,
        };
        board.ensure_skills();
        board
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextAction {
    pub step: u8,
    pub line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquationFactors {
    pub channel: bool,
    pub outlier: bool,
    pub timing: bool,
    pub packaging: bool,
}

impl EquationFactors {
    pub fn line(self) -> String {
        fn mark(ok: bool) -> &'static str {
            if ok { "ready" } else { "open" }
        }
        format!(
            "Channel {} · outlier {} · timing {} · packaging {}",
            mark(self.channel),
            mark(self.outlier),
            mark(self.timing),
            mark(self.packaging)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultImport {
    pub author: String,
    pub url: String,
    pub views: u64,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImportReport {
    pub added: usize,
    pub skipped_link: usize,
    pub skipped_numbers: usize,
    pub skipped_duplicate: usize,
}

impl ImportReport {
    pub fn line(self) -> String {
        if self.added == 0
            && self.skipped_link == 0
            && self.skipped_numbers == 0
            && self.skipped_duplicate == 0
        {
            return "The swipe file is empty. Nothing was added.".into();
        }
        format!(
            "Added {} from the swipe file. Skipped {} with no real link, {} with no number, {} already listed. None are flagged until you type that account's usual number.",
            self.added, self.skipped_link, self.skipped_numbers, self.skipped_duplicate
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresentationRead {
    pub easy: bool,
    pub no_waste: bool,
    pub mobile: bool,
    pub scrolling: bool,
    pub sound_off: bool,
}

impl PresentationRead {
    pub fn line(self, empty: bool) -> String {
        if empty {
            return "Presentation: write the post, then read it on a phone with the sound off."
                .into();
        }
        fn mark(ok: bool, name: &str) -> String {
            if ok {
                format!("{name} ok")
            } else {
                format!("{name} needs a look")
            }
        }
        format!(
            "Presentation · {} · {} · {} · {} · {}",
            mark(self.easy, "easy"),
            mark(self.no_waste, "no waste"),
            mark(self.mobile, "phone"),
            mark(self.scrolling, "scrolling"),
            mark(self.sound_off, "sound off"),
        )
    }
}

fn clean(text: &str) -> Result<String, String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        Err("Type something first.".into())
    } else {
        Ok(text)
    }
}

fn pad_slots(slots: &mut Vec<String>, len: usize) {
    slots.resize(len, String::new());
    slots.truncate(len);
}

/// Digits only, with commas or underscores allowed. `12k` and `about 10` are
/// rejected so a shorthand never becomes a precise count.
pub fn parse_count(text: &str) -> Option<u64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let digits: String = trimmed
        .chars()
        .filter(|ch| *ch != ',' && *ch != '_')
        .collect();
    if digits.is_empty() || !digits.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

pub fn image_brief_words(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn image_brief_ok(text: &str) -> bool {
    let words = image_brief_words(text);
    (1..=IMAGE_WORD_CAP).contains(&words)
}

/// A concrete http(s) link. This checks the shape, not that the page exists.
pub fn is_real_link(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.len() > 300
        || trimmed
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return false;
    }
    let Some(rest) = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains("..")
        && host.chars().any(|ch| ch.is_ascii_alphanumeric())
}

fn link_account(url: &str) -> String {
    let rest = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let mut parts = rest.split(['/', '?', '#']);
    let host = parts.next().unwrap_or("").trim_start_matches("www.");
    let first = parts.next().unwrap_or("").trim_start_matches('@');
    const GENERIC: &[&str] = &[
        "watch", "shorts", "status", "p", "post", "posts", "video", "reel", "reels", "i",
    ];
    if !first.is_empty()
        && !GENERIC.contains(&first)
        && !first.chars().all(|ch| ch.is_ascii_digit())
    {
        return first.to_string();
    }
    host.to_string()
}

pub fn read_outlier(outlier: &Outlier) -> OutlierRead {
    let post = outlier.post_count.as_ref().and_then(Figure::as_measured);
    let usual = outlier.account_usual.as_ref().and_then(Figure::as_measured);
    match (post, usual) {
        (None, _) => OutlierRead {
            multiple: None,
            flagged: false,
            reason: "No measured post number. Not flagged.".into(),
        },
        (_, None) => OutlierRead {
            multiple: None,
            flagged: false,
            reason: "No measured account average. Not flagged.".into(),
        },
        (_, Some(0)) => OutlierRead {
            multiple: None,
            flagged: false,
            reason: "Account average is 0, so there is no baseline. Not flagged.".into(),
        },
        (Some(post), Some(usual)) => {
            let multiple = post as f64 / usual as f64;
            let flagged = multiple >= OUTLIER_MULTIPLE;
            let reason = if flagged {
                format!("{multiple:.1}x this account's usual. Flagged.")
            } else {
                format!(
                    "{multiple:.1}x this account's usual. Needs {OUTLIER_MULTIPLE:.0}x to flag."
                )
            };
            OutlierRead {
                multiple: Some(multiple),
                flagged,
                reason,
            }
        }
    }
}

pub fn group_topics(outliers: &[Outlier]) -> Vec<TopicGroup> {
    let mut groups: Vec<TopicGroup> = Vec::new();
    for outlier in outliers {
        if !read_outlier(outlier).flagged {
            continue;
        }
        let topic = outlier
            .topic
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if topic.is_empty() {
            continue;
        }
        if let Some(group) = groups
            .iter_mut()
            .find(|group| group.topic.eq_ignore_ascii_case(&topic))
        {
            group.count += 1;
            if !outlier.url.is_empty() {
                group.urls.push(outlier.url.clone());
            }
        } else {
            groups.push(TopicGroup {
                topic,
                count: 1,
                urls: if outlier.url.is_empty() {
                    Vec::new()
                } else {
                    vec![outlier.url.clone()]
                },
            });
        }
    }
    groups
}

pub fn format_gaps(channels: &[Channel]) -> Vec<FormatKind> {
    let primaries: Vec<&Channel> = channels.iter().filter(|channel| channel.primary).collect();
    if primaries.is_empty() {
        return Vec::new();
    }
    FormatKind::ALL
        .into_iter()
        .filter(|kind| {
            !primaries
                .iter()
                .any(|channel| channel.formats.contains(kind))
        })
        .collect()
}

fn parse_ymd(day: &str) -> Option<(i32, u32, u32)> {
    let mut parts = day.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day_num = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) {
        return None;
    }
    if day_num == 0 || day_num > days_in_month(year, month) {
        return None;
    }
    Some((year, month, day_num))
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 30,
    }
}

fn next_day(day: &str) -> String {
    let Some((year, month, day_num)) = parse_ymd(day) else {
        return day.to_string();
    };
    let (year, month, day_num) = if day_num < days_in_month(year, month) {
        (year, month, day_num + 1)
    } else if month < 12 {
        (year, month + 1, 1)
    } else {
        (year + 1, 1, 1)
    };
    format!("{year:04}-{month:02}-{day_num:02}")
}

fn prev_day(day: &str) -> String {
    let Some((year, month, day_num)) = parse_ymd(day) else {
        return day.to_string();
    };
    let (year, month, day_num) = if day_num > 1 {
        (year, month, day_num - 1)
    } else if month > 1 {
        let prev = month - 1;
        (year, prev, days_in_month(year, prev))
    } else {
        (year - 1, 12, 31)
    };
    format!("{year:04}-{month:02}-{day_num:02}")
}

fn add_days(day: &str, delta: i32) -> String {
    if delta == 0 || parse_ymd(day).is_none() {
        return day.to_string();
    }
    let mut cursor = day.to_string();
    let step = delta.signum();
    let mut left = delta.abs();
    while left > 0 {
        let next = if step > 0 {
            next_day(&cursor)
        } else {
            prev_day(&cursor)
        };
        if next == cursor {
            break;
        }
        cursor = next;
        left -= 1;
    }
    cursor
}

/// Sakamoto's method. 0 is Sunday.
fn weekday(year: i32, month: u32, day: u32) -> Option<u8> {
    let table = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut year = year;
    if month < 3 {
        year -= 1;
    }
    let index = usize::try_from(month.checked_sub(1)?).ok()?;
    let mark = *table.get(index)?;
    let dow = (year + year / 4 - year / 100 + year / 400 + mark + day as i32).rem_euclid(7);
    u8::try_from(dow).ok()
}

pub fn is_sunday(day: &str) -> bool {
    parse_ymd(day)
        .and_then(|(year, month, day_num)| weekday(year, month, day_num))
        .is_some_and(|dow| dow == 0)
}

pub fn week_ending_sunday(day: &str) -> String {
    let Some((year, month, day_num)) = parse_ymd(day) else {
        return day.to_string();
    };
    let Some(dow) = weekday(year, month, day_num) else {
        return day.to_string();
    };
    let ahead = (7 - i32::from(dow)) % 7;
    add_days(day, ahead)
}

/// Layout for the operator screen. 3440 (21:9) gets three columns. Narrower
/// widths drop the side columns instead of squeezing the work.
pub fn operator_columns(width: f32) -> usize {
    if width >= 3000.0 {
        3
    } else if width >= 1400.0 {
        2
    } else {
        1
    }
}

pub fn review_from_days(days: &[DayReading], best_hour: Option<u8>, today: &str) -> MeasuredWeek {
    let best_hour = best_hour.filter(|hour| *hour < 24);
    let window: Vec<&DayReading> = days
        .iter()
        .rev()
        .take(7)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if window.is_empty() {
        let mut unread = MeasuredWeek::unread(today);
        unread.best_hour = best_hour;
        return unread;
    }
    let posts = window
        .iter()
        .fold(0u64, |sum, day| sum.saturating_add(day.posts));
    let views = window
        .iter()
        .fold(0u64, |sum, day| sum.saturating_add(day.views));
    let likes = window
        .iter()
        .fold(0u64, |sum, day| sum.saturating_add(day.likes));
    let days_read = window.len() as u32;
    let avg = views as f64 / f64::from(days_read);
    let latest = window.last().copied();
    let latest_views = latest.map(|day| day.views);
    let latest_vs_avg_pct = if avg > 0.0 {
        latest_views.map(|views| (views as f64 - avg) / avg * 100.0)
    } else {
        None
    };
    // max_by_key keeps the last tie, and the window is oldest-first, so a tie
    // names the later day.
    let best = window.iter().max_by_key(|day| day.views);
    let (best_day, best_day_views) = match best {
        Some(day) if day.views > 0 => (Some(day.day.clone()), Some(day.views)),
        _ => (None, None),
    };
    MeasuredWeek {
        read_on: today.to_string(),
        week_ending: week_ending_sunday(today),
        days_read,
        posts,
        views,
        likes,
        daily_avg_views: Some(avg),
        latest_vs_avg_pct,
        latest_views,
        best_day,
        best_day_views,
        best_hour,
    }
}

pub fn measured_summary(week: &MeasuredWeek) -> Vec<String> {
    if week.days_read == 0 {
        return vec!["No reading yet.".into()];
    }
    let mut lines = vec![format!(
        "{} days on file ending {}. {} posts, {} views, {} likes.",
        week.days_read, week.week_ending, week.posts, week.views, week.likes
    )];
    match week.daily_avg_views {
        None => lines.push("Daily average: no reading yet.".into()),
        Some(avg) if avg <= 0.0 => lines.push("Daily average is 0. Nothing to compare.".into()),
        Some(avg) => {
            lines.push(format!("Daily average {avg:.0} views."));
            match week.latest_vs_avg_pct {
                Some(pct) => lines.push(format!(
                    "Latest day {} views vs that average: {pct:+.0}%.",
                    week.latest_views.unwrap_or(0)
                )),
                None => lines.push("Latest day has no comparison.".into()),
            }
        }
    }
    match (&week.best_day, week.best_day_views) {
        (Some(day), Some(views)) if views > 0 => {
            lines.push(format!("Best day {day}: {views} views."));
        }
        _ => lines.push("Best day: no day with views yet.".into()),
    }
    match week.best_hour {
        Some(hour) => lines.push(format!("Best hour {hour}:00, from the measured desk.")),
        None => lines.push("Best hour: no reading yet.".into()),
    }
    lines
}

pub fn guess_summary(review: &WeeklyReview) -> Vec<String> {
    let mut lines = Vec::new();
    if review.winning_topic.trim().is_empty() {
        lines.push("Winning topic: your call, not measured yet.".into());
    } else {
        lines.push(format!(
            "Winning topic (your call): {}.",
            review.winning_topic.trim()
        ));
    }
    if review.guesses.is_empty() {
        lines.push("No guesses written.".into());
    } else {
        lines.push("Guesses:".into());
        for guess in &review.guesses {
            lines.push(format!("- {guess}"));
        }
    }
    if review.versions.is_empty() {
        lines.push("No draft versions yet.".into());
    } else {
        lines.push("Draft versions (not results):".into());
        for (index, version) in review.versions.iter().enumerate() {
            lines.push(format!("{}. {version}", index + 1));
        }
    }
    lines
}

pub fn measured_headline(board: &OperatorBoard) -> String {
    match board.latest_review() {
        Some(review) => measured_summary(&review.measured)
            .into_iter()
            .next()
            .unwrap_or_else(|| "No reading yet.".into()),
        None => "Measured week: no reading yet.".into(),
    }
}

pub fn guess_headline(board: &OperatorBoard) -> String {
    match board.latest_review() {
        None => "Guesses: none.".into(),
        Some(review)
            if review.guesses.is_empty()
                && review.versions.is_empty()
                && review.winning_topic.trim().is_empty() =>
        {
            "Guesses: none.".into()
        }
        Some(review) => format!(
            "Guesses: {} written, {} draft versions.",
            review.guesses.len(),
            review.versions.len()
        ),
    }
}

fn blank_version(what: &str) -> String {
    format!("The {what} is empty. Write it in your words. This line stays blank until you do.")
}

fn join_parts(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Five drafts built only from words already on the package. The generator
/// adds no counts and no claims.
pub fn draft_winner_versions(package: &Package, topic: &str) -> Vec<String> {
    let topic = topic.trim();
    let promise = package.promise.trim();
    let cta = package.cta.trim();
    let title = |index: usize| {
        package
            .titles
            .get(index)
            .map(String::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    let hook = |index: usize| {
        package
            .hooks
            .get(index)
            .map(String::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    let first = match title(0) {
        Some(text) => join_parts(&[text, promise]),
        None => blank_version("first title"),
    };
    let second = hook(0).map_or_else(|| blank_version("first hook"), str::to_string);
    let third = hook(1).map_or_else(|| blank_version("second hook"), str::to_string);
    let fourth = match hook(2) {
        Some(text) => join_parts(&[text, cta]),
        None => blank_version("third hook"),
    };
    let fifth = match title(4).or_else(|| title(1)) {
        Some(text) => join_parts(&[text, promise]),
        None if !topic.is_empty() => format!("Step by step: {topic}"),
        None => blank_version("fifth title"),
    };
    vec![first, second, third, fourth, fifth]
}

pub fn studio_seed(angle: &Angle, package: Option<&Package>) -> String {
    if let Some(package) = package {
        let mut lines = Vec::new();
        if let Some(hook) = package.hooks.iter().find(|hook| !hook.trim().is_empty()) {
            lines.push(hook.trim().to_string());
        } else if let Some(title) = package.titles.iter().find(|title| !title.trim().is_empty()) {
            lines.push(title.trim().to_string());
        }
        if !package.promise.trim().is_empty() {
            lines.push(package.promise.trim().to_string());
        }
        if !package.cta.trim().is_empty() {
            lines.push(package.cta.trim().to_string());
        }
        if !lines.is_empty() {
            return lines.join("\n");
        }
    }
    let subject = if angle.topic.trim().is_empty() {
        angle.only_i.trim()
    } else {
        angle.topic.trim()
    };
    if subject.is_empty() {
        String::new()
    } else {
        format!("{}: {subject}", angle.shape.label())
    }
}

const WASTE_PHRASES: &[&str] = &[
    "in this thread i will",
    "let me explain",
    "without further ado",
    "as an ai",
    "here's the thing",
    "buckle up",
];

const SOUND_PHRASES: &[&str] = &[
    "sound on",
    "unmute",
    "turn on audio",
    "listen to this",
    "with sound",
];

/// A local read of a draft. It does not tick the person's checklist.
pub fn presentation_read(text: &str) -> PresentationRead {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return PresentationRead {
            easy: false,
            no_waste: false,
            mobile: false,
            scrolling: false,
            sound_off: false,
        };
    }
    let lower = trimmed.to_lowercase();
    let lines: Vec<&str> = trimmed
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let longest = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let words = trimmed.split_whitespace().count();
    PresentationRead {
        easy: words > 0 && words <= 80 && (lines.len() >= 2 || words <= 35),
        no_waste: !WASTE_PHRASES.iter().any(|phrase| lower.contains(phrase)),
        mobile: longest <= 80,
        scrolling: longest <= 90 && (lines.len() >= 2 || words <= 40),
        sound_off: !SOUND_PHRASES.iter().any(|phrase| lower.contains(phrase)),
    }
}

pub fn equation_factors(board: &OperatorBoard) -> EquationFactors {
    let primaries = board.primary_count();
    EquationFactors {
        channel: (1..=PRIMARY_CAP).contains(&primaries),
        outlier: board
            .outliers
            .iter()
            .any(|outlier| read_outlier(outlier).flagged && !outlier.topic.trim().is_empty()),
        timing: board
            .latest_review()
            .and_then(|review| review.measured.best_hour)
            .is_some(),
        packaging: board.packages.iter().any(Package::is_ready),
    }
}

pub fn step_ready(board: &OperatorBoard, step: u8) -> bool {
    match step {
        1 => {
            let primaries = board.primary_count();
            (1..=PRIMARY_CAP).contains(&primaries)
                && !board.profile.niche.trim().is_empty()
                && !board.profile.audience.trim().is_empty()
        }
        2 => board.hand_run,
        3 => !board.angles.is_empty(),
        4 => board.packages.iter().any(Package::is_ready),
        5 => board
            .packages
            .iter()
            .any(|package| package.presentation.ready()),
        6 => board.team_checked,
        7 => board
            .latest_review()
            .is_some_and(|review| review.measured.days_read > 0),
        _ => false,
    }
}

pub fn next_action(board: &OperatorBoard) -> NextAction {
    if board.profile.niche.trim().is_empty() || board.profile.audience.trim().is_empty() {
        return NextAction {
            step: 1,
            line: "Start here: your niche, your offer, and the one person you write for.".into(),
        };
    }
    if board.watchlist.len() < WATCHLIST_TARGET {
        return NextAction {
            step: 2,
            line: format!(
                "Add accounts to watch ({}/{}).",
                board.watchlist.len(),
                WATCHLIST_TARGET
            ),
        };
    }
    let primaries = board.primary_count();
    if primaries == 0 {
        return NextAction {
            step: 1,
            line: "Pick 1 or 2 primary channels. The rest can wait.".into(),
        };
    }
    if primaries > PRIMARY_CAP {
        return NextAction {
            step: 1,
            line: "More than 2 channels are marked primary. Unmark until 1 or 2 remain.".into(),
        };
    }
    if !board.hand_run {
        return NextAction {
            step: 2,
            line: "Run channels and outliers once by hand, then mark that hand run done.".into(),
        };
    }
    if !board.weekly_ok {
        return NextAction {
            step: 7,
            line: "Say OK to the Sunday check. It stays a button. Nothing posts.".into(),
        };
    }
    if board.angles.is_empty() {
        return NextAction {
            step: 3,
            line: "Write the angle only you can take, and pick its funnel job.".into(),
        };
    }
    if !board.packages.iter().any(Package::is_ready) {
        return NextAction {
            step: 4,
            line: "Package one idea: 5 titles, 3 hooks, a promise, a CTA, and at least 2 triggers."
                .into(),
        };
    }
    if !board
        .packages
        .iter()
        .any(|package| package.presentation.ready())
    {
        return NextAction {
            step: 5,
            line: "Check the draft: easy to follow, no filler, phone, scrolling, sound off.".into(),
        };
    }
    NextAction {
        step: 7,
        line: "Sunday: read the measured week, name the winner, draft 5 new versions.".into(),
    }
}

pub fn hand_run_block(board: &OperatorBoard) -> Option<&'static str> {
    if board.profile.niche.trim().is_empty() || board.profile.audience.trim().is_empty() {
        return Some("Add your niche and the one person this is for.");
    }
    if board.watchlist.len() < WATCHLIST_TARGET {
        return Some("Add 10 accounts to watch before marking the hand run.");
    }
    let primaries = board.primary_count();
    if !(1..=PRIMARY_CAP).contains(&primaries) {
        return Some("Pick 1 or 2 primary channels.");
    }
    None
}

impl OperatorBoard {
    fn next_id(&mut self, prefix: &str) -> String {
        self.seq = self.seq.saturating_add(1);
        format!("{prefix}{}", self.seq)
    }

    pub fn ensure_skills(&mut self) {
        let mut rows = Vec::with_capacity(SkillKind::ALL.len());
        for kind in SkillKind::ALL {
            let plan = self
                .skills
                .iter()
                .find(|row| row.kind == kind)
                .map_or(SkillPlan::default(), |row| row.plan);
            rows.push(SkillRow { kind, plan });
        }
        self.skills = rows;
    }

    pub fn normalize(&mut self) {
        if !self.hand_run {
            self.weekly_ok = false;
        }
        self.ensure_skills();
        for package in &mut self.packages {
            pad_slots(&mut package.titles, TITLE_SLOTS);
            pad_slots(&mut package.hooks, HOOK_SLOTS);
        }
        if self.reviews.len() > REVIEW_CAP {
            let extra = self.reviews.len() - REVIEW_CAP;
            self.reviews.drain(0..extra);
        }
    }

    pub fn primary_count(&self) -> usize {
        self.channels
            .iter()
            .filter(|channel| channel.primary)
            .count()
    }

    pub fn flagged_count(&self) -> usize {
        self.outliers
            .iter()
            .filter(|outlier| read_outlier(outlier).flagged)
            .count()
    }

    pub fn latest_review(&self) -> Option<&WeeklyReview> {
        self.reviews.last()
    }

    pub fn set_hours_text(&mut self, text: &str) -> Result<(), String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            self.profile.hours_per_week = None;
            return Ok(());
        }
        if !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
            return Err("Hours need digits only, like 6. A blank field means no reading.".into());
        }
        let hours: u16 = trimmed
            .parse()
            .map_err(|_| "Hours need digits only.".to_string())?;
        if hours > 168 {
            return Err("Hours in a week stop at 168.".into());
        }
        self.profile.hours_per_week = Some(hours as u8);
        Ok(())
    }

    pub fn add_channel(&mut self, platform: &str) -> Result<usize, String> {
        let platform = clean(platform)?;
        if self.channels.len() >= CHANNEL_CAP {
            return Err("Eight channels is the list. Remove one first.".into());
        }
        let role = CHANNEL_PRESETS
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(&platform))
            .map_or(ChannelRole::RentedReach, |(_, role)| *role);
        let id = self.next_id("c");
        self.channels.push(Channel {
            id,
            name: platform.clone(),
            platform,
            followers: None,
            role,
            primary: false,
            formats: Vec::new(),
        });
        Ok(self.channels.len() - 1)
    }

    pub fn set_channel_name(&mut self, index: usize, name: &str) {
        if let Some(channel) = self.channels.get_mut(index) {
            channel.name = name.trim().to_string();
        }
    }

    pub fn set_followers_text(&mut self, index: usize, text: &str) -> Result<(), String> {
        let Some(channel) = self.channels.get_mut(index) else {
            return Err("That channel is gone.".into());
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            channel.followers = None;
            return Ok(());
        }
        let Some(value) = parse_count(trimmed) else {
            return Err("Followers need a full number, like 1200. No k, no guesses.".into());
        };
        channel.followers = Some(Figure::measured(value, "typed by you"));
        Ok(())
    }

    pub fn toggle_role(&mut self, index: usize) {
        if let Some(channel) = self.channels.get_mut(index) {
            channel.role = channel.role.cycle();
        }
    }

    pub fn toggle_format(&mut self, index: usize, kind: FormatKind) {
        let Some(channel) = self.channels.get_mut(index) else {
            return;
        };
        if let Some(pos) = channel.formats.iter().position(|item| *item == kind) {
            channel.formats.remove(pos);
        } else {
            channel.formats.push(kind);
        }
    }

    pub fn set_primary(&mut self, index: usize, on: bool) -> Result<(), String> {
        if self.channels.get(index).is_none() {
            return Err("That channel is gone.".into());
        }
        if on {
            let others = self
                .channels
                .iter()
                .enumerate()
                .filter(|(slot, channel)| *slot != index && channel.primary)
                .count();
            if others >= PRIMARY_CAP {
                return Err(
                    "Two channels already carry the week. Unmark one before adding another.".into(),
                );
            }
        }
        if let Some(channel) = self.channels.get_mut(index) {
            channel.primary = on;
        }
        Ok(())
    }

    pub fn remove_channel(&mut self, index: usize) -> bool {
        if index >= self.channels.len() {
            return false;
        }
        self.channels.remove(index);
        true
    }

    pub fn add_watch(&mut self, handle: &str, platform: &str, url: &str) -> Result<(), String> {
        let handle = handle.trim().trim_start_matches('@').to_string();
        if handle.is_empty() || handle.chars().any(|ch| ch.is_whitespace()) {
            return Err("Type the account handle, with no spaces.".into());
        }
        if !is_real_link(url) {
            return Err("Paste a real link, starting with https://.".into());
        }
        let platform = if platform.trim().is_empty() {
            "X".to_string()
        } else {
            platform.trim().to_string()
        };
        let url = url.trim().to_string();
        if self.watchlist.iter().any(|account| {
            account.url == url
                || (account.handle.eq_ignore_ascii_case(&handle)
                    && account.platform.eq_ignore_ascii_case(&platform))
        }) {
            return Err("That account is already on the watchlist.".into());
        }
        if self.watchlist.len() >= WATCH_CAP {
            return Err(format!(
                "The watchlist holds {WATCH_CAP}. Remove one first."
            ));
        }
        self.watchlist.push(WatchAccount {
            handle,
            platform,
            url,
        });
        Ok(())
    }

    pub fn remove_watch(&mut self, index: usize) -> bool {
        if index >= self.watchlist.len() {
            return false;
        }
        self.watchlist.remove(index);
        true
    }

    pub fn add_outlier(
        &mut self,
        url: &str,
        topic: &str,
        post_number: &str,
        usual_number: &str,
    ) -> Result<OutlierRead, String> {
        if !is_real_link(url) {
            return Err("Every outlier needs a real link, starting with https://.".into());
        }
        let Some(post) = parse_count(post_number) else {
            return Err(
                "Type the post's number as digits, like 12000. A link alone is not an outlier."
                    .into(),
            );
        };
        let url = url.trim().to_string();
        if self.outliers.iter().any(|outlier| outlier.url == url) {
            return Err("That link is already in the outlier list.".into());
        }
        if self.outliers.len() >= OUTLIER_CAP {
            return Err(format!(
                "The outlier list holds {OUTLIER_CAP}. Remove one first."
            ));
        }
        let usual = if usual_number.trim().is_empty() {
            None
        } else {
            let Some(value) = parse_count(usual_number) else {
                return Err(
                    "The account's usual number needs digits, like 4000. Leave it blank if you have not read it."
                        .into(),
                );
            };
            Some(Figure::measured(value, "typed by you"))
        };
        let id = self.next_id("o");
        let outlier = Outlier {
            id,
            account: link_account(&url),
            url,
            topic: topic.split_whitespace().collect::<Vec<_>>().join(" "),
            metric: "typed".into(),
            post_count: Some(Figure::measured(post, "typed by you")),
            account_usual: usual,
            note: String::new(),
        };
        let read = read_outlier(&outlier);
        self.outliers.push(outlier);
        Ok(read)
    }

    pub fn set_outlier_topic(&mut self, index: usize, topic: &str) {
        if let Some(outlier) = self.outliers.get_mut(index) {
            outlier.topic = topic.trim().to_string();
        }
    }

    pub fn set_outlier_usual(&mut self, index: usize, text: &str) -> Result<(), String> {
        let Some(outlier) = self.outliers.get_mut(index) else {
            return Err("That outlier is gone.".into());
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            outlier.account_usual = None;
            return Ok(());
        }
        let Some(value) = parse_count(trimmed) else {
            return Err("The usual number needs digits. A guess is not saved here.".into());
        };
        outlier.account_usual = Some(Figure::measured(value, "typed by you"));
        Ok(())
    }

    pub fn remove_outlier(&mut self, index: usize) -> bool {
        if index >= self.outliers.len() {
            return false;
        }
        self.outliers.remove(index);
        true
    }

    pub fn import_vault(&mut self, rows: &[VaultImport]) -> ImportReport {
        let mut report = ImportReport::default();
        for row in rows {
            if !is_real_link(&row.url) {
                report.skipped_link += 1;
                continue;
            }
            let url = row.url.trim().to_string();
            if self.outliers.iter().any(|outlier| outlier.url == url) {
                report.skipped_duplicate += 1;
                continue;
            }
            let (value, metric, source) = if row.views > 0 {
                (row.views, "views", "swipe file views")
            } else {
                let engagement = row
                    .likes
                    .saturating_add(row.reposts.saturating_mul(2))
                    .saturating_add(row.replies);
                if engagement == 0 {
                    report.skipped_numbers += 1;
                    continue;
                }
                (
                    engagement,
                    "engagement",
                    "swipe file engagement (likes + 2 x reposts + replies)",
                )
            };
            if self.outliers.len() >= OUTLIER_CAP {
                break;
            }
            let account = {
                let author = row.author.trim().trim_start_matches('@');
                if author.is_empty() {
                    link_account(&url)
                } else {
                    author.to_string()
                }
            };
            let id = self.next_id("o");
            self.outliers.push(Outlier {
                id,
                account,
                url,
                topic: String::new(),
                metric: metric.into(),
                post_count: Some(Figure::measured(value, source)),
                account_usual: None,
                note: String::new(),
            });
            report.added += 1;
        }
        report
    }

    pub fn add_angle(
        &mut self,
        topic: &str,
        only_i: &str,
        proof: ProofMode,
        funnel: FunnelJob,
        shape: AngleShape,
    ) -> Result<String, String> {
        let topic = clean(topic)?;
        if self.angles.len() >= ANGLE_CAP {
            return Err(format!(
                "The angle list holds {ANGLE_CAP}. Remove one first."
            ));
        }
        let id = self.next_id("a");
        self.angles.push(Angle {
            id: id.clone(),
            topic,
            only_i: only_i.split_whitespace().collect::<Vec<_>>().join(" "),
            proof,
            funnel,
            shape,
        });
        Ok(id)
    }

    pub fn angle_mut(&mut self, id: &str) -> Option<&mut Angle> {
        self.angles.iter_mut().find(|angle| angle.id == id)
    }

    pub fn remove_angle(&mut self, id: &str) -> bool {
        let before = self.angles.len();
        self.angles.retain(|angle| angle.id != id);
        self.packages.retain(|package| package.angle_id != id);
        before != self.angles.len()
    }

    pub fn package_for(&self, angle_id: &str) -> Option<&Package> {
        self.packages
            .iter()
            .find(|package| package.angle_id == angle_id)
    }

    pub fn package_mut(&mut self, angle_id: &str) -> Option<&mut Package> {
        self.packages
            .iter_mut()
            .find(|package| package.angle_id == angle_id)
    }

    pub fn ensure_package(&mut self, angle_id: &str) -> Result<(), String> {
        if self.angles.iter().all(|angle| angle.id != angle_id) {
            return Err("Pick an angle first.".into());
        }
        if self.package_for(angle_id).is_some() {
            return Ok(());
        }
        let id = self.next_id("p");
        let mut package = Package {
            id,
            angle_id: angle_id.to_string(),
            titles: Vec::new(),
            image_brief: String::new(),
            hooks: Vec::new(),
            promise: String::new(),
            cta: String::new(),
            triggers: Triggers::default(),
            presentation: Presentation::default(),
        };
        pad_slots(&mut package.titles, TITLE_SLOTS);
        pad_slots(&mut package.hooks, HOOK_SLOTS);
        self.packages.push(package);
        Ok(())
    }

    pub fn cycle_skill(&mut self, kind: SkillKind) {
        self.ensure_skills();
        if let Some(row) = self.skills.iter_mut().find(|row| row.kind == kind) {
            row.plan = row.plan.cycle();
        }
        self.team_checked = true;
    }

    pub fn mark_hand_run(&mut self) -> Result<(), String> {
        if let Some(block) = hand_run_block(self) {
            return Err(block.into());
        }
        self.hand_run = true;
        Ok(())
    }

    pub fn allow_weekly(&mut self) -> Result<(), String> {
        if !self.hand_run {
            return Err("Run steps 1 and 2 by hand first. The Sunday check stays off.".into());
        }
        self.weekly_ok = true;
        Ok(())
    }

    fn review_slot(&mut self, week_ending: &str) -> &mut WeeklyReview {
        if self
            .reviews
            .iter()
            .any(|review| review.week_ending == week_ending)
        {
            return self
                .reviews
                .iter_mut()
                .find(|review| review.week_ending == week_ending)
                .expect("the week was just found");
        }
        self.reviews.push(WeeklyReview {
            week_ending: week_ending.to_string(),
            measured: MeasuredWeek::unread(week_ending),
            guesses: Vec::new(),
            winning_topic: String::new(),
            winning_package_id: String::new(),
            versions: Vec::new(),
        });
        if self.reviews.len() > REVIEW_CAP {
            let extra = self.reviews.len() - REVIEW_CAP;
            self.reviews.drain(0..extra);
        }
        self.reviews.last_mut().expect("a review was just pushed")
    }

    pub fn record_measured(&mut self, week: MeasuredWeek) {
        let ending = week.week_ending.clone();
        if let Some(review) = self
            .reviews
            .iter_mut()
            .find(|review| review.week_ending == ending)
        {
            review.measured = week;
            return;
        }
        self.reviews.push(WeeklyReview {
            week_ending: ending,
            measured: week,
            guesses: Vec::new(),
            winning_topic: String::new(),
            winning_package_id: String::new(),
            versions: Vec::new(),
        });
        if self.reviews.len() > REVIEW_CAP {
            let extra = self.reviews.len() - REVIEW_CAP;
            self.reviews.drain(0..extra);
        }
    }

    pub fn add_guess(&mut self, week_ending: &str, text: &str) -> Result<(), String> {
        let text = clean(text)?;
        let review = self.review_slot(week_ending);
        if review
            .guesses
            .iter()
            .any(|guess| guess.eq_ignore_ascii_case(&text))
        {
            return Err("That guess is already written down.".into());
        }
        if review.guesses.len() >= 20 {
            return Err("20 guesses is enough. Remove one.".into());
        }
        review.guesses.push(text);
        Ok(())
    }

    pub fn remove_guess(&mut self, week_ending: &str, index: usize) -> bool {
        let Some(review) = self
            .reviews
            .iter_mut()
            .find(|review| review.week_ending == week_ending)
        else {
            return false;
        };
        if index >= review.guesses.len() {
            return false;
        }
        review.guesses.remove(index);
        true
    }

    pub fn set_winning_topic(&mut self, week_ending: &str, topic: &str) {
        let topic = topic.trim().to_string();
        self.review_slot(week_ending).winning_topic = topic;
    }

    pub fn set_winning_package(&mut self, week_ending: &str, package_id: &str) {
        self.review_slot(week_ending).winning_package_id = package_id.to_string();
    }

    pub fn draft_versions_for(
        &mut self,
        week_ending: &str,
        package_id: &str,
    ) -> Result<(), String> {
        let Some(package) = self
            .packages
            .iter()
            .find(|package| package.id == package_id)
            .cloned()
        else {
            return Err("Pick a package first. The 5 versions copy its words.".into());
        };
        let topic = self
            .angles
            .iter()
            .find(|angle| angle.id == package.angle_id)
            .map_or(String::new(), |angle| angle.topic.clone());
        let versions = draft_winner_versions(&package, &topic);
        let review = self.review_slot(week_ending);
        review.winning_package_id = package_id.to_string();
        review.versions = versions;
        Ok(())
    }
}

pub fn operator_file(data_root: &Path) -> PathBuf {
    data_root.join(OPERATOR_FILE)
}

pub fn load_operator(data_root: &Path) -> OperatorBoard {
    let mut board: OperatorBoard = std::fs::read_to_string(operator_file(data_root))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    board.normalize();
    board
}

pub fn save_operator(data_root: &Path, board: &OperatorBoard) -> Result<(), String> {
    std::fs::create_dir_all(data_root).map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(board).map_err(|error| error.to_string())?;
    std::fs::write(operator_file(data_root), text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_with_context() -> OperatorBoard {
        let mut board = OperatorBoard::default();
        board.profile.niche = "desk tools".into();
        board.profile.offer = "a calmer way to post".into();
        board.profile.audience = "Sam, who posts daily and hates planning".into();
        board
    }

    fn fill_watchlist(board: &mut OperatorBoard) {
        for index in 0..WATCHLIST_TARGET {
            board
                .add_watch(
                    &format!("acct{index}"),
                    "X",
                    &format!("https://x.com/acct{index}"),
                )
                .unwrap();
        }
    }

    #[test]
    fn draft_only_and_the_roi_line_is_not_a_reading() {
        assert!(DRAFT_ONLY);
        assert!(ROI_RULE.contains("not a measured"));
        assert!(APPROVAL_LINE.contains("Draft only"));
        assert_eq!(STEPS.len(), 7);
        assert_eq!(STEPS[0].index, 1);
        assert_eq!(STEPS[6].index, 7);
    }

    #[test]
    fn empty_board_asks_for_context_before_anything_else() {
        let action = next_action(&OperatorBoard::default());
        assert_eq!(action.step, 1);
        assert!(action.line.contains("one person"));
        assert!(!step_ready(&OperatorBoard::default(), 1));
    }

    #[test]
    fn next_action_walks_the_seven_steps() {
        let mut board = board_with_context();
        let action = next_action(&board);
        assert_eq!(action.step, 2);
        assert!(action.line.contains("0/10"));
        fill_watchlist(&mut board);
        assert_eq!(next_action(&board).step, 1);
        assert!(next_action(&board).line.contains("primary"));
        let x = board.add_channel("X").unwrap();
        board.set_primary(x, true).unwrap();
        assert!(next_action(&board).line.contains("hand"));
        board.mark_hand_run().unwrap();
        assert!(next_action(&board).line.contains("Sunday"));
        board.allow_weekly().unwrap();
        assert_eq!(next_action(&board).step, 3);
        let angle = board
            .add_angle(
                "shipping weekly",
                "I build the desk",
                ProofMode::BuildInPublic,
                FunnelJob::TofReach,
                AngleShape::HowTo,
            )
            .unwrap();
        assert_eq!(next_action(&board).step, 4);
        board.ensure_package(&angle).unwrap();
        {
            let package = board.package_mut(&angle).unwrap();
            package.titles[0] = "Ship the weekly post".into();
            package.hooks[0] = "Open the desk. Write one post.".into();
            package.image_brief = "One post this week".into();
            package.promise = "You leave with a draft.".into();
            package.cta = "Write yours today.".into();
            package.triggers.novelty = true;
            package.triggers.self_interest = true;
        }
        assert!(board.packages[0].is_ready());
        assert_eq!(next_action(&board).step, 5);
        board.package_mut(&angle).unwrap().presentation = Presentation {
            easy: true,
            no_waste: true,
            mobile: true,
            scrolling: true,
            sound_off: true,
        };
        assert_eq!(next_action(&board).step, 7);
        assert!(next_action(&board).line.contains("measured"));
    }

    #[test]
    fn primary_cap_and_format_gaps() {
        let mut board = OperatorBoard::default();
        let x = board.add_channel("X").unwrap();
        let yt = board.add_channel("YouTube").unwrap();
        let blog = board.add_channel("Blog").unwrap();
        board.set_primary(x, true).unwrap();
        board.set_primary(yt, true).unwrap();
        assert!(board.set_primary(blog, true).is_err());
        assert_eq!(board.primary_count(), 2);
        board.toggle_format(x, FormatKind::ShortWritten);
        board.toggle_format(yt, FormatKind::LongVideo);
        let gaps = format_gaps(&board.channels);
        assert_eq!(gaps, vec![FormatKind::ShortVideo, FormatKind::LongWritten]);
        assert!(format_gaps(&[]).is_empty());
        assert_eq!(board.channels[yt].role, ChannelRole::OwnedTrust);
        assert_eq!(board.channels[x].role, ChannelRole::RentedReach);
    }

    #[test]
    fn counts_reject_shorthand_and_guesses() {
        assert_eq!(parse_count("1,200"), Some(1200));
        assert_eq!(parse_count("1_200"), Some(1200));
        assert_eq!(parse_count("12k"), None);
        assert_eq!(parse_count("about 10"), None);
        assert_eq!(parse_count("12.4"), None);
        assert_eq!(parse_count(""), None);
        let mut board = OperatorBoard::default();
        assert!(board.set_hours_text("six").is_err());
        assert!(board.set_hours_text("200").is_err());
        board.set_hours_text("6").unwrap();
        assert_eq!(board.profile.hours_per_week, Some(6));
        board.set_hours_text("").unwrap();
        assert_eq!(board.profile.hours_per_week, None);
        let index = board.add_channel("X").unwrap();
        assert!(board.set_followers_text(index, "about 1000").is_err());
        assert!(board.channels[index].followers.is_none());
        board.set_followers_text(index, "1,200").unwrap();
        assert_eq!(
            board.channels[index]
                .followers
                .as_ref()
                .unwrap()
                .as_measured(),
            Some(1200)
        );
    }

    #[test]
    fn outliers_need_a_real_link_and_a_measured_baseline() {
        assert!(is_real_link("https://x.com/alice/status/1"));
        assert!(!is_real_link("x.com/alice/status/1"));
        assert!(!is_real_link("javascript:alert(1)"));
        assert!(!is_real_link("https://localhost/post"));
        let mut board = OperatorBoard::default();
        assert!(
            board
                .add_outlier("https://x.com/alice/status/1", "shipping", "", "100")
                .is_err()
        );
        let read = board
            .add_outlier("https://x.com/alice/status/1", "shipping", "9000", "")
            .unwrap();
        assert!(!read.flagged);
        assert!(read.multiple.is_none());
        assert!(read.reason.contains("Not flagged"));
        board.set_outlier_usual(0, "3000").unwrap();
        let read = read_outlier(&board.outliers[0]);
        assert!(read.flagged);
        assert!((read.multiple.unwrap() - 3.0).abs() < 0.001);
        board.set_outlier_usual(0, "4000").unwrap();
        let read = read_outlier(&board.outliers[0]);
        assert!(!read.flagged);
        assert!(read.multiple.unwrap() < OUTLIER_MULTIPLE);
        board.outliers[0].account_usual = Some(Figure {
            kind: FigureKind::Guess,
            value: 10,
            source: "guess".into(),
        });
        let read = read_outlier(&board.outliers[0]);
        assert!(!read.flagged);
        assert!(read.multiple.is_none());
        board.outliers[0].account_usual = Some(Figure::measured(0, "typed by you"));
        assert!(!read_outlier(&board.outliers[0]).flagged);
    }

    #[test]
    fn topics_group_only_flagged_posts_with_a_name() {
        let mut board = OperatorBoard::default();
        board
            .add_outlier(
                "https://x.com/a/status/1",
                "Shipping weekly",
                "9000",
                "2000",
            )
            .unwrap();
        board
            .add_outlier(
                "https://x.com/b/status/2",
                "shipping weekly",
                "1000",
                "2000",
            )
            .unwrap();
        board
            .add_outlier("https://x.com/c/status/3", "", "9000", "2000")
            .unwrap();
        let groups = group_topics(&board.outliers);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].count, 1);
        assert_eq!(groups[0].topic, "Shipping weekly");
        assert_eq!(board.flagged_count(), 2);
    }

    #[test]
    fn packaging_rules_and_trigger_stack() {
        assert!(!image_brief_ok(""));
        assert!(image_brief_ok("One calm weekly desk"));
        assert!(!image_brief_ok("one two three four five six"));
        let mut triggers = Triggers::default();
        assert!(!triggers.ready());
        triggers.toggle("novelty");
        assert!(!triggers.ready());
        triggers.toggle("emotion");
        assert!(triggers.ready());
        assert_eq!(triggers.stacked(), 2);
        let mut presentation = Presentation::default();
        assert!(!presentation.ready());
        for key in ["easy", "no_waste", "mobile", "scrolling", "sound_off"] {
            presentation.toggle(key);
        }
        assert!(presentation.ready());
    }

    #[test]
    fn sunday_math_for_the_known_week() {
        assert!(is_sunday("2026-11-29"));
        assert!(!is_sunday("2026-12-02"));
        assert_eq!(week_ending_sunday("2026-12-02"), "2026-12-06");
        assert_eq!(week_ending_sunday("2026-11-29"), "2026-11-29");
        assert_eq!(operator_columns(3440.0), 3);
        assert_eq!(operator_columns(1920.0), 2);
        assert_eq!(operator_columns(800.0), 1);
    }

    #[test]
    fn review_uses_only_the_last_seven_measured_days() {
        let mut days = Vec::new();
        for index in 0..10 {
            days.push(DayReading {
                day: format!("2026-11-{index:02}"),
                posts: 1,
                views: 1,
                likes: 0,
            });
        }
        for offset in 0..7 {
            days.push(DayReading {
                day: format!("2026-11-{:02}", 10 + offset),
                posts: 1,
                views: 10,
                likes: 2,
            });
        }
        let week = review_from_days(&days, Some(9), "2026-12-02");
        assert_eq!(week.days_read, 7);
        assert_eq!(week.views, 70);
        assert!((week.daily_avg_views.unwrap() - 10.0).abs() < 0.001);
        assert_eq!(week.latest_vs_avg_pct.unwrap().round() as i64, 0);
        assert_eq!(week.best_hour, Some(9));
        assert_eq!(week.week_ending, "2026-12-06");
        let quiet = review_from_days(&[], Some(30), "2026-12-02");
        assert_eq!(quiet.days_read, 0);
        assert!(quiet.daily_avg_views.is_none());
        assert!(quiet.latest_vs_avg_pct.is_none());
        assert!(quiet.best_hour.is_none());
        assert_eq!(
            measured_summary(&quiet),
            vec!["No reading yet.".to_string()]
        );
        let zeros = vec![DayReading {
            day: "2026-12-01".into(),
            posts: 0,
            views: 0,
            likes: 0,
        }];
        let flat = review_from_days(&zeros, None, "2026-12-02");
        assert!(flat.latest_vs_avg_pct.is_none());
        assert!(
            measured_summary(&flat)
                .iter()
                .any(|line| line.contains("Nothing to compare"))
        );
    }

    #[test]
    fn latest_day_versus_a_real_average() {
        let days = vec![
            DayReading {
                day: "2026-11-30".into(),
                posts: 0,
                views: 0,
                likes: 0,
            },
            DayReading {
                day: "2026-12-01".into(),
                posts: 1,
                views: 100,
                likes: 10,
            },
            DayReading {
                day: "2026-12-02".into(),
                posts: 1,
                views: 300,
                likes: 20,
            },
        ];
        let week = review_from_days(&days, None, "2026-12-02");
        assert_eq!(week.posts, 2);
        assert_eq!(week.views, 400);
        assert!((week.daily_avg_views.unwrap() - (400.0 / 3.0)).abs() < 0.001);
        let pct = week.latest_vs_avg_pct.unwrap();
        assert!((pct - 125.0).abs() < 0.2, "{pct}");
        assert_eq!(week.best_day.as_deref(), Some("2026-12-02"));
        let tie = vec![
            DayReading {
                day: "2026-12-01".into(),
                posts: 1,
                views: 300,
                likes: 1,
            },
            DayReading {
                day: "2026-12-02".into(),
                posts: 1,
                views: 300,
                likes: 1,
            },
        ];
        let tied = review_from_days(&tie, None, "2026-12-02");
        assert_eq!(tied.best_day.as_deref(), Some("2026-12-02"));
    }

    #[test]
    fn guesses_stay_out_of_the_measured_lines_and_survive_a_reread() {
        let mut board = OperatorBoard::default();
        let week = review_from_days(
            &[DayReading {
                day: "2026-12-02".into(),
                posts: 1,
                views: 50,
                likes: 3,
            }],
            Some(9),
            "2026-12-02",
        );
        board.record_measured(week);
        let ending = board.latest_review().unwrap().week_ending.clone();
        board
            .add_guess(&ending, "views will hit 99999 next week")
            .unwrap();
        board.set_winning_topic(&ending, "shipping");
        let review = board.latest_review().unwrap();
        let measured = measured_summary(&review.measured).join("\n");
        let guesses = guess_summary(review).join("\n");
        assert!(!measured.contains("99999"));
        assert!(!measured.contains("shipping"));
        assert!(!measured.to_lowercase().contains("guess"));
        assert!(guesses.contains("99999"));
        assert!(guesses.contains("your call"));
        let again = review_from_days(
            &[DayReading {
                day: "2026-12-02".into(),
                posts: 2,
                views: 80,
                likes: 4,
            }],
            Some(9),
            "2026-12-02",
        );
        board.record_measured(again);
        let review = board.latest_review().unwrap();
        assert_eq!(review.measured.views, 80);
        assert_eq!(review.guesses.len(), 1);
        assert_eq!(review.winning_topic, "shipping");
    }

    #[test]
    fn versions_copy_the_users_words_and_invent_no_digits() {
        let package = Package {
            id: "p1".into(),
            angle_id: "a1".into(),
            titles: vec![
                "Ship the weekly post".into(),
                String::new(),
                String::new(),
                String::new(),
                "A calmer Friday draft".into(),
            ],
            image_brief: "One post".into(),
            hooks: vec![
                "Open the desk.".into(),
                "Write one post.".into(),
                "Stop at the draft.".into(),
            ],
            promise: "You leave with a draft.".into(),
            cta: "Write yours.".into(),
            triggers: Triggers::default(),
            presentation: Presentation::default(),
        };
        let versions = draft_winner_versions(&package, "shipping");
        assert_eq!(versions.len(), WINNER_VERSIONS);
        let blob = versions.join("\n");
        assert!(!blob.chars().any(|ch| ch.is_ascii_digit()));
        assert!(blob.contains("Ship the weekly post"));
        assert!(blob.contains("Open the desk."));
        for banned in ["unlock", "delve", "leverage", "game-changer", "as an ai"] {
            assert!(!blob.to_lowercase().contains(banned), "{banned}");
        }
        let empty = Package {
            id: "p".into(),
            angle_id: "a".into(),
            titles: vec![String::new(); 5],
            image_brief: String::new(),
            hooks: vec![String::new(); 3],
            promise: String::new(),
            cta: String::new(),
            triggers: Triggers::default(),
            presentation: Presentation::default(),
        };
        let blanks = draft_winner_versions(&empty, "");
        assert!(
            blanks
                .iter()
                .all(|line| !line.chars().any(|ch| ch.is_ascii_digit()))
        );
        assert!(blanks[0].contains("first title is empty"));
    }

    #[test]
    fn hand_run_blocks_until_the_inputs_exist_and_weekly_waits() {
        let mut board = board_with_context();
        assert!(board.mark_hand_run().is_err());
        fill_watchlist(&mut board);
        assert!(board.mark_hand_run().is_err());
        let index = board.add_channel("X").unwrap();
        board.set_primary(index, true).unwrap();
        board.mark_hand_run().unwrap();
        assert!(board.allow_weekly().is_ok());
        board.hand_run = false;
        board.normalize();
        assert!(!board.weekly_ok);
        assert!(board.allow_weekly().is_err());
    }

    #[test]
    fn vault_import_keeps_real_numbers_and_does_not_flag() {
        let mut board = OperatorBoard::default();
        let report = board.import_vault(&[
            VaultImport {
                author: "alice".into(),
                url: "not a link".into(),
                views: 10,
                likes: 1,
                reposts: 0,
                replies: 0,
            },
            VaultImport {
                author: "bob".into(),
                url: "https://x.com/bob/status/2".into(),
                views: 0,
                likes: 0,
                reposts: 0,
                replies: 0,
            },
            VaultImport {
                author: "cara".into(),
                url: "https://x.com/cara/status/3".into(),
                views: 0,
                likes: 4,
                reposts: 1,
                replies: 2,
            },
            VaultImport {
                author: "cara".into(),
                url: "https://x.com/cara/status/3".into(),
                views: 20,
                likes: 1,
                reposts: 0,
                replies: 0,
            },
        ]);
        assert_eq!(report.added, 1);
        assert_eq!(report.skipped_link, 1);
        assert_eq!(report.skipped_numbers, 1);
        assert_eq!(report.skipped_duplicate, 1);
        assert_eq!(board.flagged_count(), 0);
        assert_eq!(board.outliers[0].post_count.as_ref().unwrap().value, 8);
        assert!(board.outliers[0].account_usual.is_none());
        assert!(report.line().contains("None are flagged"));
        assert_eq!(
            board.import_vault(&[]).line(),
            "The swipe file is empty. Nothing was added."
        );
    }

    #[test]
    fn presentation_read_catches_audio_and_filler() {
        let empty = presentation_read("  ");
        assert!(!empty.easy);
        assert!(empty.line(true).contains("sound off"));
        let quiet = presentation_read("Open the desk.\nWrite one post.");
        assert!(quiet.sound_off);
        assert!(quiet.no_waste);
        assert!(quiet.mobile);
        let loud = presentation_read("Unmute this. Sound on for the story.");
        assert!(!loud.sound_off);
        let filler =
            presentation_read("Let me explain the whole system in this thread I will cover.");
        assert!(!filler.no_waste);
    }

    #[test]
    fn board_round_trips_and_repairs_a_weekly_flag_without_a_hand_run() {
        let dir = tempfile::tempdir().unwrap();
        let mut board = board_with_context();
        fill_watchlist(&mut board);
        let index = board.add_channel("Newsletter").unwrap();
        board.set_primary(index, true).unwrap();
        board.mark_hand_run().unwrap();
        board.allow_weekly().unwrap();
        board.cycle_skill(SkillKind::Copywriting);
        let angle = board
            .add_angle(
                "ops",
                "I run the desk",
                ProofMode::Proof,
                FunnelJob::BofConvert,
                AngleShape::StepByStep,
            )
            .unwrap();
        board.ensure_package(&angle).unwrap();
        save_operator(dir.path(), &board).unwrap();
        let loaded = load_operator(dir.path());
        assert_eq!(loaded.profile.audience, board.profile.audience);
        assert!(loaded.weekly_ok);
        assert!(loaded.team_checked);
        assert_eq!(loaded.packages[0].titles.len(), TITLE_SLOTS);
        assert_eq!(loaded.packages[0].hooks.len(), HOOK_SLOTS);
        assert_eq!(loaded.skills.len(), 4);
        assert_eq!(loaded.skills[0].plan, SkillPlan::Hire);
        let mut tampered = loaded;
        tampered.hand_run = false;
        tampered.weekly_ok = true;
        tampered.normalize();
        assert!(!tampered.weekly_ok);
        assert_eq!(
            load_operator(&dir.path().join("missing")),
            OperatorBoard::default()
        );
    }

    #[test]
    fn studio_seed_uses_the_package_words() {
        let angle = Angle {
            id: "a".into(),
            topic: "shipping".into(),
            only_i: "I build it".into(),
            proof: ProofMode::BuildInPublic,
            funnel: FunnelJob::TofReach,
            shape: AngleShape::HowTo,
        };
        assert_eq!(studio_seed(&angle, None), "How-to: shipping");
        let package = Package {
            id: "p".into(),
            angle_id: "a".into(),
            titles: vec!["Title".into()],
            image_brief: String::new(),
            hooks: vec!["Open the desk.".into()],
            promise: "A draft.".into(),
            cta: "Write it.".into(),
            triggers: Triggers::default(),
            presentation: Presentation::default(),
        };
        let seed = studio_seed(&angle, Some(&package));
        assert!(seed.starts_with("Open the desk."));
        assert!(seed.contains("A draft."));
        assert!(!seed.chars().any(|ch| ch.is_ascii_digit()));
    }
}
