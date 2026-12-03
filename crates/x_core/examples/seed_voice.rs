//! Seeds an Ignition data dir with posts for a manual end-to-end check.
//! Not shipped; run with `cargo run -p termy_x --example seed_voice -- <dir>`.

use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("data dir"));
    termy_x::trends_desk::mc_schema::ensure_schema(&root).expect("schema");
    let now = termy_x::time::unix_now();

    // Eight short posts, eight long ones with a strong contrarian opener.
    // The playbook should find "long" and the contrarian opener beat median.
    for n in 0..8 {
        let id = format!("short-{n}");
        termy_x::trends_desk::mc_schema::record_published(
            &root,
            &id,
            "me",
            "ship it",
            "u",
            "auto",
            now - n * 86_400,
        );
        termy_x::trends_desk::mc_schema::snapshot_metrics(
            &root, &id, "me", 3, 0, 1, 100, 0, 0, now,
        );
    }
    for n in 0..8 {
        let id = format!("long-{n}");
        let text = "Nobody talks about this: the hardest part of shipping is \
                    deciding what not to build, and most teams never do that \
                    work because it feels like saying no to the future.";
        termy_x::trends_desk::mc_schema::record_published(
            &root,
            &id,
            "me",
            text,
            "u",
            "auto",
            now - n * 86_400,
        );
        termy_x::trends_desk::mc_schema::snapshot_metrics(
            &root, &id, "me", 40, 6, 12, 9_000, 0, 0, now,
        );
    }
    println!("seeded 16 posts into {}", root.display());
}
