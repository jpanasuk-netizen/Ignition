//! The Ignition tab: today's post, today's five replies, and whether it worked.
//!
//! `brief_lines` renders the panel text so empty states are asserted
//! headlessly; `ignition_view` lays them out with the design tokens.

use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::trends_desk::ignition::{EmptyReason, IgnitionBrief};

use super::design::*;
use super::{TrendsDesk, button};

/// One line per thing the panel says. Pure, so tests can read it.
pub fn brief_lines(brief: &IgnitionBrief) -> Vec<String> {
    let mut out = Vec::new();
    out.push(format!(
        "{} · {} day streak",
        brief.date, brief.streak_days
    ));
    out.push("Today's post".to_string());
    match &brief.idea {
        Some(idea) => {
            out.push(idea.title.clone());
            out.push(idea.text.clone());
        }
        None => out.push("No idea yet. Pick an idea from Content Map.".to_string()),
    }
    out.push("Today's replies".to_string());
    if brief.replies.is_empty() {
        out.push(match brief.empty_reason {
            Some(EmptyReason::NoFreshReplies) => {
                "Nothing fresh to reply to. Fetch the Reply Feed.".to_string()
            }
            _ => "Nothing yet. Fetch the Reply Feed.".to_string(),
        });
    } else {
        for pick in &brief.replies {
            out.push(format!(
                "@{} · {}m ago · {:.0}/h",
                pick.author,
                pick.age_secs / 60,
                pick.heat
            ));
        }
    }
    out.push("Did it work".to_string());
    match &brief.did_it_work.yesterday {
        Some(day) => out.push(format!(
            "Yesterday · {} post(s) · {} views · {} replies",
            day.posts, day.views, day.replies
        )),
        None => out.push("Day 1 — post something and this fills in tomorrow.".to_string()),
    }
    if let Some(window) = &brief.did_it_work.window_7 {
        out.push(format!(
            "7-day likes {:+.0}% · views {:+.0}%",
            window.delta_likes, window.delta_views
        ));
    }
    if let Some(hour) = brief.did_it_work.best_hour {
        out.push(format!("Best hour · {hour}:00"));
    }
    if let Some(top) = &brief.did_it_work.top_post {
        out.push(format!("Top post · {} views", top.views));
    }
    out
}

fn heading(text: &str) -> gpui_kit::AnyElement {
    div()
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TX_SECONDARY))
        .child(text.to_string())
        .into_any_element()
}

impl TrendsDesk {
    pub(crate) fn ignition_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let Some(brief) = &self.ignition else {
            return div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(heading("IGNITION"))
                .child("Reading the desk…")
                .child(button(
                    "desk-ignition-refresh",
                    "Refresh",
                    false,
                    cx.listener(|this, _, _, cx| this.refresh_ignition(cx)),
                ))
                .into_any_element();
        };

        let streak = format!("{} day streak", brief.streak_days);
        let mut page = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(heading("IGNITION"))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(rgb(if brief.streak_days > 0 { AC_GOLD } else { TX_MUTED }))
                            .child(streak),
                    ),
            )
            // Today's post
            .child(heading("TODAY'S POST"))
            .child(
                match &brief.idea {
                    Some(idea) => div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .p(px(12.0))
                        .rounded(px(10.0))
                        .bg(rgb(BG_CARD))
                        .border_1()
                        .border_color(rgb(BD_FOCUS))
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(TX_PRIMARY))
                                .child(idea.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .whitespace_normal()
                                .text_color(rgb(TX_SECONDARY))
                                .child(idea.text.clone()),
                        ),
                    None => div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child("No idea yet.")
                        .child(button(
                            "desk-ignition-map",
                            "Open Content Map",
                            false,
                            cx.listener(|this, _, _, cx| this.nav(termy_x::trends_desk::Nav::ContentMap, cx)),
                        )),
                },
            )
            // Today's replies
            .child(heading("TODAY'S REPLIES"))
            .child(if brief.replies.is_empty() {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        match brief.empty_reason {
                            Some(EmptyReason::NoFreshReplies) => "Nothing fresh right now.",
                            _ => "No replies picked yet.",
                        }
                        .to_string(),
                    )
                    .child(button(
                        "desk-ignition-fetch",
                        "Fetch the Reply Feed",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.nav(termy_x::trends_desk::Nav::Columns, cx)
                        }),
                    ))
                    .into_any_element()
            } else {
                let mut list = div().flex().flex_col().gap(px(8.0));
                for pick in &brief.replies {
                    let url = pick.url.clone();
                    list = list.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .p(px(12.0))
                            .rounded(px(10.0))
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(rgb(BD_FOCUS))
                            // Who and how hot, in one scannable line.
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(TX_PRIMARY))
                                            .child(format!("@{}", pick.author)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(rgb(AC_GOLD))
                                            .child(format!(
                                                "{}m · {:.0}/h",
                                                pick.age_secs / 60,
                                                pick.heat
                                            )),
                                    ),
                            )
                            // The post itself — the whole reason the row exists.
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .line_height(px(20.0))
                                    .whitespace_normal()
                                    .text_color(rgb(TX_PRIMARY))
                                    .child(pick.text.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .items_center()
                                    .child(button(
                                        SharedString::from(format!(
                                            "desk-ignition-reply-{}",
                                            pick.card_id
                                        )),
                                        "Reply",
                                        true,
                                        cx.listener(move |this, _, _, cx| {
                                            this.open_status_link(&url, cx);
                                        }),
                                    )),
                            ),
                    );
                }
                list.into_any_element()
            })
            // Did it work
            .child(heading("DID IT WORK"))
            .child(div().flex().flex_col().gap(px(4.0)).children(
                brief_lines(brief)
                    .into_iter()
                    .filter(|line| {
                        !line.starts_with("Today's") && !line.starts_with("DID IT")
                    })
                    .skip(1)
                    .map(|line| {
                        div()
                            .text_size(px(13.0))
                            .text_color(rgb(TX_SECONDARY))
                            .child(line)
                    }),
            ));
        page = page.child(button(
            "desk-ignition-refresh",
            "Refresh",
            false,
            cx.listener(|this, _, _, cx| this.refresh_ignition(cx)),
        ));
        page.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brief_lines_render_every_panel_and_its_next_action() {
        let empty = IgnitionBrief::empty("2026-11-29");
        let lines = brief_lines(&empty);
        assert!(lines.iter().any(|line| line.contains("Today's post")));
        assert!(lines.iter().any(|line| line.contains("Pick an idea")));
        assert!(lines.iter().any(|line| line.contains("Day 1")));
        assert!(lines.iter().any(|line| line.contains("day streak")));
    }

    #[test]
    fn brief_lines_show_a_pick_and_yesterday() {
        let mut brief = IgnitionBrief::empty("2026-11-29");
        brief.streak_days = 4;
        brief.idea = Some(termy_x::trends_desk::ignition::PostIdea {
            title: "The F-150 sponge".into(),
            text: "detail the trucks".into(),
            source: termy_x::trends_desk::ignition::IdeaSource::ContentMap,
        });
        brief.replies = vec![termy_x::trends_desk::ignition::ReplyPick {
            card_id: "1".into(),
            author: "ada".into(),
            text: "hi".into(),
            url: "https://x.com/ada/status/1".into(),
            heat: 640.0,
            age_secs: 120,
        }];
        brief.did_it_work.yesterday = Some(termy_x::trends_desk::ignition::DayResult {
            day: "2026-11-28".into(),
            posts: 1,
            views: 12_400,
            likes: 300,
            replies: 3,
        });
        let lines = brief_lines(&brief);
        assert!(lines.iter().any(|line| line.contains("4 day streak")));
        assert!(lines.iter().any(|line| line.contains("F-150")));
        assert!(lines.iter().any(|line| line.contains("640/h")));
        assert!(lines.iter().any(|line| line.contains("Yesterday")));
    }
}
