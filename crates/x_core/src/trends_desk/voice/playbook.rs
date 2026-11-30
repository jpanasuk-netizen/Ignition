//! Strategy read out of the author's own metrics. Pure, no I/O.

use serde::{Deserialize, Serialize};

use super::profile::{PublishedPost, classify_opener, word_tokens};

/// A finding needs this many qualifying posts before it is shown.
pub const MIN_FINDING_SAMPLE: usize = 8;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlaybookEntry {
    pub finding: String,
    pub lift: f32,
    pub n: u32,
    pub source: String,
}

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let mid = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    }
}

/// Median of a group over the median of everything. `None` when there is no
/// baseline, so a finding never reports infinity.
fn lift_hits(hits: &[f64], all: &[f64]) -> Option<f32> {
    if hits.is_empty() || all.is_empty() {
        return None;
    }
    let mut base = all.to_vec();
    let base = median(&mut base);
    if base <= 0.0 {
        return None;
    }
    let mut hits = hits.to_vec();
    Some((median(&mut hits) / base) as f32)
}

fn entry(finding: String, lift: f32, n: usize, source: &str) -> PlaybookEntry {
    PlaybookEntry {
        finding,
        lift,
        n: n as u32,
        source: source.to_string(),
    }
}

/// Which bucket beats the median. `bucket` maps a post to a label, or `None`
/// to skip it.
fn bucket_lift<F>(
    posts: &[PublishedPost],
    all: &[f64],
    source: &str,
    noun: &str,
    bucket: F,
) -> Vec<PlaybookEntry>
where
    F: Fn(&PublishedPost) -> Option<String>,
{
    use std::collections::HashMap;
    let mut groups: HashMap<String, Vec<f64>> = HashMap::new();
    for post in posts {
        if let Some(label) = bucket(post) {
            groups.entry(label).or_default().push(post.performance());
        }
    }
    let mut out = Vec::new();
    for (label, hits) in groups {
        if hits.len() < MIN_FINDING_SAMPLE {
            continue;
        }
        let Some(lift) = lift_hits(&hits, all) else {
            continue;
        };
        if lift >= 1.05 || lift <= 0.95 {
            out.push(entry(
                format!("{label} {noun}"),
                lift,
                hits.len(),
                source,
            ));
        }
    }
    out.sort_by(|left, right| {
        right
            .lift
            .partial_cmp(&left.lift)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// Every finding the archive supports, strongest first.
pub fn playbook(posts: &[PublishedPost]) -> Vec<PlaybookEntry> {
    if posts.len() < MIN_FINDING_SAMPLE {
        return Vec::new();
    }
    let all: Vec<f64> = posts.iter().map(PublishedPost::performance).collect();

    // Method lift.
    let by_method = bucket_lift(posts, &all, "method", "posts", |post| {
        let method = post.method.trim();
        (!method.is_empty()).then(|| method.to_string())
    });

    // Hour block lift (3-hour local blocks).
    let by_hour = bucket_lift(posts, &all, "hour", "posts", |post| {
        let block = post.hour / 3;
        let start = block * 3;
        Some(format!("{start:02}:00-{:02}:59", start + 2))
    });

    // Length: short vs long, whichever side is bigger.
    let by_length = bucket_lift(posts, &all, "length", "posts", |post| {
        let words = word_tokens(&post.text).len();
        Some(if words <= 12 { "short".to_string() } else { "long".to_string() })
    });

    // Opener class lift.
    let by_opener = bucket_lift(posts, &all, "opener", "posts", |post| {
        Some(format!("{} opener", classify_opener(&post.text).label()))
    });

    let mut out = Vec::new();
    out.extend(by_method);
    out.extend(by_hour);
    out.extend(by_length);
    out.extend(by_opener);
    out.sort_by(|left, right| {
        right
            .lift
            .partial_cmp(&left.lift)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out.truncate(6);
    out
}

/// One line per finding, ready for the Ignition panel.
pub fn playbook_lines(entries: &[PlaybookEntry]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| {
            format!(
                "{} beat your median by {:.1}x (n={})",
                entry.finding, entry.lift, entry.n
            )
        })
        .collect()
}

/// The honest empty state, so the panel names the next step.
pub fn playbook_empty_line(sample: usize) -> String {
    format!("Your playbook starts at {MIN_FINDING_SAMPLE} posts ({sample} of {MIN_FINDING_SAMPLE}).")
}
