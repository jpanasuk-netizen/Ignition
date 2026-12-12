//! Breakout: is a post taking off right now, or did it peak an hour ago?
//!
//! Heat is engagement per hour since the post went up, a lifetime average.
//! A post that got everything in its first hour and has been dead since
//! still reads hot. Two reads of the same post, minutes apart, show the pace
//! *now*, which is what "about to go viral" means when you are picking what
//! to reply to. The reply feed floats breakouts up and sinks cooling posts.
//!
//! Nothing is estimated. With one read there is no breakout reading at all,
//! and the badge names the real counts gained and the real time between reads.

use std::collections::HashMap;

use super::domain::SourcePost;
use super::pack::heat_score;

/// Reads closer together than this are too short to call a pace.
pub const MIN_WINDOW_SECS: i64 = 120;
/// Reads further apart than this say nothing about "now".
pub const MAX_WINDOW_SECS: i64 = 6 * 3600;
/// Weighted engagement a post must gain between reads to be a breakout.
pub const MIN_GAIN: f64 = 10.0;
/// Pace now over the lifetime average that counts as taking off.
pub const BREAKOUT_RATIO: f64 = 1.5;
/// Pace now under this share of the lifetime average reads as cooling.
pub const COOLING_RATIO: f64 = 0.5;

/// One earlier read of a post: when it was seen and its counts then.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PriorRead {
    pub seen_unix: i64,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
    pub views: u64,
}

impl PriorRead {
    pub fn of(post: &SourcePost, seen_unix: i64) -> Self {
        Self {
            seen_unix,
            likes: post.likes,
            reposts: post.reposts,
            replies: post.replies,
            views: post.views,
        }
    }

    fn weighted(self) -> f64 {
        weighted(self.likes, self.reposts, self.replies, self.views)
    }
}

/// The weights heat uses: likes, reposts twice, replies, views per hundred.
pub fn weighted(likes: u64, reposts: u64, replies: u64, views: u64) -> f64 {
    likes as f64 + reposts as f64 * 2.0 + replies as f64 + views as f64 / 100.0
}

/// What a post did between two reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Breakout {
    pub gained_likes: u64,
    pub gained_reposts: u64,
    pub gained_replies: u64,
    pub gained_views: u64,
    pub window_secs: i64,
    /// Weighted engagement per hour between the two reads.
    pub recent_per_hour: f64,
    /// Weighted engagement per hour since the post went up (heat).
    pub lifetime_per_hour: f64,
}

impl Breakout {
    fn gained(&self) -> f64 {
        weighted(
            self.gained_likes,
            self.gained_reposts,
            self.gained_replies,
            self.gained_views,
        )
    }

    /// Pace now over the lifetime average. `None` for a post with no pace.
    pub fn ratio(&self) -> Option<f64> {
        (self.lifetime_per_hour > 0.0).then(|| self.recent_per_hour / self.lifetime_per_hour)
    }

    pub fn is_breakout(&self) -> bool {
        self.gained() >= MIN_GAIN && self.ratio().is_some_and(|ratio| ratio >= BREAKOUT_RATIO)
    }

    pub fn is_cooling(&self) -> bool {
        !self.is_breakout() && self.ratio().is_some_and(|ratio| ratio < COOLING_RATIO)
    }

    /// The card line. Steady posts get none, so the badge means something.
    pub fn badge(&self) -> Option<String> {
        let ratio = self.ratio()?;
        let window = short_window(self.window_secs);
        let gains = self.gains_line();
        if self.is_breakout() {
            Some(format!(
                "Breaking out: {ratio:.1}× its average pace · {gains} in {window}"
            ))
        } else if self.is_cooling() {
            let gains = if gains.is_empty() {
                "nothing new".to_string()
            } else {
                gains
            };
            let pct = (ratio * 100.0).round();
            Some(format!(
                "Cooling: {pct}% of its average pace · {gains} in {window} · the crowd is moving on"
            ))
        } else {
            None
        }
    }

    /// Multiplier on the reply-opportunity score: breakouts float up (capped,
    /// so one spike cannot bury everything), cooling posts sink, steady stay.
    pub fn rank_boost(&self) -> f64 {
        if self.is_breakout() {
            self.ratio().unwrap_or(1.0).clamp(BREAKOUT_RATIO, 4.0)
        } else if self.is_cooling() {
            0.6
        } else {
            1.0
        }
    }

    /// The two biggest real gains, in the order a reader cares about.
    fn gains_line(&self) -> String {
        [
            (self.gained_likes, "likes"),
            (self.gained_reposts, "reposts"),
            (self.gained_replies, "replies"),
            (self.gained_views, "views"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .take(2)
        .map(|(count, label)| format!("+{} {label}", compact(count)))
        .collect::<Vec<_>>()
        .join(", ")
    }
}

/// The reading between an earlier read and the post as it is now. `None`
/// when the reads are too close, too far apart, the counts went down (a
/// parse miss or deleted engagement), or the post has no time to rate.
pub fn breakout(prior: PriorRead, post: &SourcePost, now: i64) -> Option<Breakout> {
    let window_secs = now - prior.seen_unix;
    if !(MIN_WINDOW_SECS..=MAX_WINDOW_SECS).contains(&window_secs) {
        return None;
    }
    let current = PriorRead::of(post, now);
    if current.weighted() < prior.weighted() {
        return None;
    }
    let lifetime_per_hour = heat_score(post, now)?;
    let reading = Breakout {
        gained_likes: post.likes.saturating_sub(prior.likes),
        gained_reposts: post.reposts.saturating_sub(prior.reposts),
        gained_replies: post.replies.saturating_sub(prior.replies),
        gained_views: post.views.saturating_sub(prior.views),
        window_secs,
        recent_per_hour: 0.0,
        lifetime_per_hour,
    };
    let hours = window_secs as f64 / 3600.0;
    Some(Breakout {
        recent_per_hour: reading.gained() / hours,
        ..reading
    })
}

/// Refresh the readings for a fresh batch: a post with a usable earlier read
/// gets a new reading, any other post in the batch loses its stale one.
pub fn update_breakouts(
    readings: &mut HashMap<String, Breakout>,
    posts: &[SourcePost],
    priors: &HashMap<String, PriorRead>,
    now: i64,
) {
    for post in posts {
        match priors
            .get(&post.id)
            .and_then(|prior| breakout(*prior, post, now))
        {
            Some(reading) => {
                readings.insert(post.id.clone(), reading);
            }
            None => {
                readings.remove(&post.id);
            }
        }
    }
}

fn short_window(secs: i64) -> String {
    let minutes = (secs / 60).max(1);
    if minutes < 60 {
        format!("{minutes}m")
    } else if minutes % 60 == 0 {
        format!("{}h", minutes / 60)
    } else {
        format!("{}h {}m", minutes / 60, minutes % 60)
    }
}

/// 950, 1.2k, 34k, 1.5M: counts as a card shows them.
pub fn compact(count: u64) -> String {
    if count < 1_000 {
        count.to_string()
    } else if count < 10_000 {
        format!("{:.1}k", count as f64 / 1_000.0)
    } else if count < 1_000_000 {
        format!("{}k", count / 1_000)
    } else {
        format!("{:.1}M", count as f64 / 1_000_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_700_000_000;

    fn post(id: &str, mins_old: i64, likes: u64, reposts: u64, views: u64) -> SourcePost {
        SourcePost {
            id: id.into(),
            author: "ada".into(),
            created_at: Some((NOW - mins_old * 60).to_string()),
            likes,
            reposts,
            views,
            ..SourcePost::default()
        }
    }

    fn read(mins_ago: i64, likes: u64, reposts: u64, views: u64) -> PriorRead {
        PriorRead {
            seen_unix: NOW - mins_ago * 60,
            likes,
            reposts,
            views,
            ..PriorRead::default()
        }
    }

    #[test]
    fn an_accelerating_post_breaks_out_with_its_real_gains() {
        // Two hours old, then 400 likes and 60 reposts in the last 15 minutes.
        let now = post("1", 120, 900, 100, 20_000);
        let reading = breakout(read(15, 500, 40, 12_000), &now, NOW).unwrap();
        assert!(reading.is_breakout(), "{reading:?}");
        let badge = reading.badge().unwrap();
        assert!(
            badge.starts_with("Breaking out: 3.7× its average pace"),
            "{badge}"
        );
        assert!(badge.contains("+400 likes, +60 reposts in 15m"), "{badge}");
        assert!(reading.rank_boost() > 1.0);
    }

    #[test]
    fn a_steady_post_gets_no_badge_and_no_boost() {
        // 600 likes over 60 minutes, 150 of them in the last 15: same pace.
        let now = post("2", 60, 600, 0, 0);
        let reading = breakout(read(15, 450, 0, 0), &now, NOW).unwrap();
        assert!(!reading.is_breakout());
        assert!(!reading.is_cooling());
        assert!(reading.badge().is_none());
        assert!((reading.rank_boost() - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_post_that_peaked_reads_cooling_and_sinks() {
        let now = post("3", 120, 1_000, 50, 0);
        let reading = breakout(read(20, 995, 50, 0), &now, NOW).unwrap();
        assert!(reading.is_cooling(), "{reading:?}");
        let badge = reading.badge().unwrap();
        assert!(
            badge.starts_with("Cooling: 3% of its average pace"),
            "{badge}"
        );
        assert!(badge.contains("+5 likes in 20m"), "{badge}");
        assert!(reading.rank_boost() < 1.0);

        let flat = breakout(read(20, 1_000, 50, 0), &now, NOW).unwrap();
        assert!(flat.badge().unwrap().contains("nothing new in 20m"));
    }

    #[test]
    fn no_reading_without_two_honest_reads() {
        let now = post("4", 60, 300, 0, 0);
        assert!(
            breakout(read(1, 100, 0, 0), &now, NOW).is_none(),
            "too close"
        );
        assert!(
            breakout(read(7 * 60, 100, 0, 0), &now, NOW).is_none(),
            "too old"
        );
        assert!(
            breakout(read(10, 900, 0, 0), &now, NOW).is_none(),
            "went down"
        );
        let undated = SourcePost {
            created_at: None,
            ..now
        };
        assert!(breakout(read(10, 100, 0, 0), &undated, NOW).is_none());
        // A tiny gain is not a breakout, whatever the ratio says.
        let quiet = post("5", 600, 20, 0, 0);
        let reading = breakout(read(10, 15, 0, 0), &quiet, NOW).unwrap();
        assert!(!reading.is_breakout());
    }

    #[test]
    fn a_batch_update_sets_new_readings_and_clears_stale_ones() {
        let hot = post("hot", 120, 900, 100, 20_000);
        let fresh = post("fresh", 5, 30, 0, 0);
        let mut priors = HashMap::new();
        priors.insert("hot".to_string(), read(15, 500, 40, 12_000));
        let mut readings = HashMap::new();
        let stale = breakout(read(15, 500, 40, 12_000), &hot, NOW).unwrap();
        readings.insert("fresh".to_string(), stale);
        update_breakouts(&mut readings, &[hot, fresh], &priors, NOW);
        assert!(readings.get("hot").is_some_and(Breakout::is_breakout));
        assert!(!readings.contains_key("fresh"), "no prior read, no reading");
    }

    #[test]
    fn counts_and_windows_read_like_a_card() {
        assert_eq!(compact(950), "950");
        assert_eq!(compact(1_250), "1.2k");
        assert_eq!(compact(34_900), "34k");
        assert_eq!(compact(1_500_000), "1.5M");
        assert_eq!(short_window(90), "1m");
        assert_eq!(short_window(14 * 60), "14m");
        assert_eq!(short_window(2 * 3600), "2h");
        assert_eq!(short_window(65 * 60), "1h 5m");
    }
}
