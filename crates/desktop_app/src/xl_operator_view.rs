//! The Equation tab: the weekly operator.
//!
//! One step at a time. Typing stays in memory until it pauses. Nothing here
//! posts, replies, likes, follows, or sends a DM. Measured numbers and
//! guesses are drawn in separate blocks.

use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::trends_desk::{
    APPROVAL_LINE, CHANNEL_PRESETS, DayReading, EQUATION, FormatKind, Nav, PRESENTATION_KEYS,
    PostMethod, ROI_RULE, SCALE_NOTE, SOURCE_LABEL, STEPS, TRIGGER_KEYS, VaultImport,
    WATCH_PLATFORMS, equation_factors, format_gaps, group_topics, guess_headline, guess_summary,
    hand_run_block, image_attention_line, image_brief_ok, image_brief_words, like_gap_line,
    measured_headline,
    measured_summary, next_action, operator_columns, presentation_read, read_outlier,
    review_from_days, signal_rows, step_ready, studio_seed,
};

use super::super::design::*;
use super::super::{Field, TrendsDesk, button};
use super::{LoopConfirm, OperatorSlot, heading, muted, panel};

fn clip_head(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn clip_tail(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        text.to_string()
    } else {
        let skip = count - max + 1;
        let mut out: String = text.chars().skip(skip).collect();
        out.insert(0, '…');
        out
    }
}

fn window_text(text: &str, active: bool) -> String {
    if active {
        clip_tail(text, 72)
    } else {
        clip_head(text, 72)
    }
}

impl TrendsDesk {
    fn finish_operator_edit(&mut self) {
        self.dk.operator_dirty = false;
        self.dk.operator_dirty_since = None;
        self.save_operator_file();
    }

    fn operator_open_step(&self) -> u8 {
        match self.dk.operator_step {
            1..=7 => self.dk.operator_step,
            _ => 1,
        }
    }

    fn set_operator_step(&mut self, step: u8) {
        self.commit_operator_draft();
        if self.dk.operator_dirty {
            self.finish_operator_edit();
        }
        self.dk.operator_step = step.clamp(1, 7);
        self.field = None;
    }

    fn operator_add_channel(&mut self, platform: &str) {
        self.commit_operator_draft();
        match self.dk.operator.add_channel(platform) {
            Ok(_) => {
                self.dk.note = format!(
                    "{platform} added. The role is a suggestion. Mark primary only for 1 or 2."
                );
                self.finish_operator_edit();
            }
            Err(error) => self.dk.note = error,
        }
    }

    fn operator_add_watch(&mut self) {
        self.commit_operator_draft();
        let platform = if self.dk.watch_platform.trim().is_empty() {
            "X".to_string()
        } else {
            self.dk.watch_platform.clone()
        };
        match self
            .dk
            .operator
            .add_watch(&self.dk.watch_handle, &platform, &self.dk.watch_url)
        {
            Ok(()) => {
                self.dk.watch_handle.clear();
                self.dk.watch_url.clear();
                if self.dk.operator_slot == Some(OperatorSlot::WatchHandle)
                    || self.dk.operator_slot == Some(OperatorSlot::WatchUrl)
                {
                    self.dk.operator_draft.clear();
                }
                self.dk.note = format!(
                    "Watching {}/{}. Nothing was followed.",
                    self.dk.operator.watchlist.len(),
                    termy_x::trends_desk::WATCHLIST_TARGET
                );
                self.finish_operator_edit();
            }
            Err(error) => self.dk.note = error,
        }
    }

    fn operator_add_outlier(&mut self) {
        self.commit_operator_draft();
        match self.dk.operator.add_outlier(
            &self.dk.outlier_url,
            &self.dk.outlier_topic,
            &self.dk.outlier_count,
            &self.dk.outlier_usual,
        ) {
            Ok(read) => {
                self.dk.outlier_url.clear();
                self.dk.outlier_count.clear();
                self.dk.outlier_usual.clear();
                self.dk.note = read.reason;
                self.finish_operator_edit();
            }
            Err(error) => self.dk.note = error,
        }
    }

    fn operator_import_vault(&mut self) {
        self.commit_operator_draft();
        let rows: Vec<VaultImport> = self
            .dk
            .vault
            .entries
            .iter()
            .map(|entry| VaultImport {
                author: entry.author.clone(),
                url: entry.url.clone(),
                views: entry.views,
                likes: entry.likes,
                reposts: entry.reposts,
                replies: entry.replies,
            })
            .collect();
        let report = self.dk.operator.import_vault(&rows);
        self.dk.note = report.line();
        self.finish_operator_edit();
    }

    fn operator_add_angle(&mut self) {
        self.commit_operator_draft();
        match self.dk.operator.add_angle(
            &self.dk.angle_topic,
            &self.dk.angle_only,
            self.dk.angle_proof,
            self.dk.angle_funnel,
            self.dk.angle_shape,
        ) {
            Ok(id) => {
                self.dk.operator_angle = id;
                self.dk.angle_topic.clear();
                self.dk.angle_only.clear();
                self.dk.note = "Angle saved. It does not post.".into();
                self.finish_operator_edit();
            }
            Err(error) => self.dk.note = error,
        }
    }

    fn operator_send_angle_to_ideas(&mut self) {
        self.commit_operator_draft();
        let Some(angle_id) = self.operator_angle_id() else {
            self.dk.note = "Add an angle first.".into();
            return;
        };
        let Some(angle) = self
            .dk
            .operator
            .angles
            .iter()
            .find(|angle| angle.id == angle_id)
            .cloned()
        else {
            return;
        };
        let topic_name = {
            let niche = self.dk.operator.profile.niche.trim();
            if niche.is_empty() {
                "Operator".to_string()
            } else {
                niche.to_string()
            }
        };
        let topic_index = if let Some(index) = self
            .dk
            .map
            .topics
            .iter()
            .position(|topic| topic.name.eq_ignore_ascii_case(&topic_name))
        {
            index
        } else {
            match self.dk.map.add_topic(&topic_name) {
                Ok(index) => index,
                Err(error) => {
                    self.dk.note = error;
                    return;
                }
            }
        };
        let sub_index = if let Some(index) = self.dk.map.topics[topic_index]
            .subtopics
            .iter()
            .position(|sub| sub.name.eq_ignore_ascii_case("Angles"))
        {
            index
        } else {
            match self.dk.map.add_subtopic(topic_index, "Angles") {
                Ok(index) => index,
                Err(error) => {
                    self.dk.note = error;
                    return;
                }
            }
        };
        let text = angle.idea_line(&self.dk.operator.profile.audience);
        match self.dk.map.add_idea(topic_index, sub_index, &text) {
            Ok(_) => {
                self.save_map();
                self.dk.note = "Added the angle to Ideas. It does not post.".into();
            }
            Err(error) => self.dk.note = error,
        }
    }

    fn open_operator_draft(
        &mut self,
        text: &str,
        topic: &str,
        remix: bool,
        cx: &mut Context<Self>,
    ) {
        self.commit_operator_draft();
        if self.dk.operator_dirty {
            self.finish_operator_edit();
        }
        let audience = self.dk.operator.profile.audience.trim().to_string();
        let niche = self.dk.operator.profile.niche.trim().to_string();
        self.studio.method = if remix {
            PostMethod::WinnerRemix
        } else {
            PostMethod::DanKoe
        };
        self.studio.idea = topic.to_string();
        self.studio.notes = if audience.is_empty() {
            "Draft only. Do not invent numbers.".into()
        } else {
            format!("One person: {audience}. Draft only. Do not invent numbers.")
        };
        self.studio.quote_url.clear();
        if self.studio.topic.trim().is_empty() {
            self.studio.topic = if niche.is_empty() {
                topic.to_string()
            } else {
                niche
            };
        }
        let body = if text.trim().is_empty() {
            "Write this in your words."
        } else {
            text
        };
        self.open_studio_with_text(body, topic, cx);
        self.studio.status =
            "Draft only. Nothing was posted. Publish stays on the confirm button in Write.".into();
    }

    fn operator_read_week(&mut self) {
        self.commit_operator_draft();
        let Some(brief) = self.ignition.clone() else {
            self.dk.note =
                "Refresh Today first. No number is filled in until a reading exists.".into();
            return;
        };
        if brief.date.trim().is_empty() {
            self.dk.note = "Today has no date yet. Refresh Today. Nothing was guessed.".into();
            return;
        }
        let days: Vec<DayReading> = brief
            .did_it_work
            .series
            .iter()
            .map(|day| DayReading {
                day: day.day.clone(),
                posts: day.posts,
                views: day.views,
                likes: day.likes,
            })
            .collect();
        let week = review_from_days(&days, brief.did_it_work.best_hour, &brief.date);
        let headline = measured_summary(&week)
            .into_iter()
            .next()
            .unwrap_or_else(|| "No reading yet.".into());
        self.dk.operator.record_measured(week);
        self.dk.note = format!("Measured week saved. {headline}");
        self.finish_operator_edit();
    }

    fn operator_add_guess(&mut self) {
        self.commit_operator_draft();
        let Some(ending) = self.operator_week_ending() else {
            self.dk.note = "Refresh Today first. A guess needs a real week beside it.".into();
            return;
        };
        match self.dk.operator.add_guess(&ending, &self.dk.guess_line) {
            Ok(()) => {
                self.dk.guess_line.clear();
                if self.dk.operator_slot == Some(OperatorSlot::Guess) {
                    self.dk.operator_draft.clear();
                }
                self.dk.note = "Guess saved in the guess list. It is not a result.".into();
                self.finish_operator_edit();
            }
            Err(error) => self.dk.note = error,
        }
    }

    fn operator_draft_versions(&mut self) {
        self.commit_operator_draft();
        let Some(ending) = self.operator_week_ending() else {
            self.dk.note = "Refresh Today first. Versions wait for a real week.".into();
            return;
        };
        let Some(angle_id) = self.operator_angle_id() else {
            self.dk.note = "Add an angle before drafting versions.".into();
            return;
        };
        let Some(package_id) = self
            .dk
            .operator
            .package_for(&angle_id)
            .map(|package| package.id.clone())
        else {
            self.dk.note = "Start a package on that angle first.".into();
            return;
        };
        match self.dk.operator.draft_versions_for(&ending, &package_id) {
            Ok(()) => {
                self.dk.note =
                    "5 drafts are ready. They are not results, and nothing was posted.".into();
                self.finish_operator_edit();
            }
            Err(error) => self.dk.note = error,
        }
    }

    fn op_chip(
        &self,
        id: String,
        label: &str,
        value: &str,
        slot: OperatorSlot,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let active = self.field == Some(Field::OperatorLine) && self.dk.operator_slot == Some(slot);
        let live = if active {
            self.dk.operator_draft.as_str()
        } else {
            value
        };
        let window = window_text(live, active);
        let caret = if active && self.caret_blink_on {
            "▏"
        } else {
            ""
        };
        let shown = if window.is_empty() {
            if active {
                format!("{label}: {caret}")
            } else {
                label.to_string()
            }
        } else {
            format!("{label}: {window}{caret}")
        };
        button(
            SharedString::from(id),
            shown,
            active,
            cx.listener(move |this, _, window, cx| {
                this.focus_operator_slot(slot);
                this.focus_handle.focus(window, cx);
                cx.notify();
            }),
        )
    }

    pub(crate) fn equation_strip(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let action = next_action(&self.dk.operator);
        panel()
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(AC_CYAN))
                    .child("EQUATION"),
            )
            .child(muted(EQUATION))
            .child(muted(action.line.clone()))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(measured_headline(&self.dk.operator)),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(guess_headline(&self.dk.operator)),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(SOURCE_LABEL),
            )
            .child(button(
                "desk-ignition-equation",
                "Open Equation",
                false,
                cx.listener(move |this, _, _, cx| {
                    this.set_operator_step(action.step);
                    this.nav(Nav::Operator, cx);
                }),
            ))
            .into_any_element()
    }

    fn operator_review_blocks(&self) -> gpui_kit::AnyElement {
        let measured = self.dk.operator.latest_review().map_or_else(
            || vec!["No reading yet.".into()],
            |review| measured_summary(&review.measured),
        );
        let guesses = self
            .dk
            .operator
            .latest_review()
            .map_or_else(|| vec!["No guesses written.".into()], guess_summary);
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                panel()
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(AC_CYAN))
                            .child("MEASURED"),
                    )
                    .children(measured.into_iter().map(muted)),
            )
            .child(
                panel()
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(AC_GOLD))
                            .child("GUESSES"),
                    )
                    .children(guesses.into_iter().map(muted)),
            )
            .into_any_element()
    }

    fn operator_channels(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let board = &self.dk.operator;
        let mut presets = div().flex().flex_wrap().gap(px(8.0));
        for (name, _) in CHANNEL_PRESETS {
            let owned = (*name).to_string();
            let label = format!("Add {name}");
            presets = presets.child(button(
                SharedString::from(format!("desk-eq-add-{name}")),
                label,
                false,
                cx.listener(move |this, _, _, cx| {
                    this.operator_add_channel(&owned);
                    cx.notify();
                }),
            ));
        }
        let gaps = format_gaps(&board.channels);
        let gap_line = if board.primary_count() == 0 {
            "Pick a primary channel before the gaps mean anything.".to_string()
        } else if gaps.is_empty() {
            "Primary channels cover all four formats.".to_string()
        } else {
            let names = gaps
                .iter()
                .map(|kind| kind.label())
                .collect::<Vec<_>>()
                .join(", ");
            format!("Missing on the primary channels: {names}.")
        };
        let channel_rows: Vec<_> = board
            .channels
            .iter()
            .enumerate()
            .map(|(index, channel)| {
                let followers = channel
                    .followers
                    .as_ref()
                    .filter(|figure| figure.as_measured().is_some())
                    .map_or(String::new(), |figure| figure.value.to_string());
                (
                    index,
                    channel.name.clone(),
                    followers,
                    channel.role,
                    channel.primary,
                    channel.formats.clone(),
                )
            })
            .collect();
        let niche = board.profile.niche.clone();
        let offer = board.profile.offer.clone();
        let audience = board.profile.audience.clone();
        let hours = board
            .profile
            .hours_per_week
            .map_or(String::new(), |hours| hours.to_string());
        let strength = board.profile.strength;
        let team = board.profile.team;
        let mut cards = div().flex().flex_col().gap(px(8.0));
        for (index, name, followers, role, primary, formats) in channel_rows {
            let mut formats_row = div().flex().flex_wrap().gap(px(6.0));
            for kind in FormatKind::ALL {
                let on = formats.contains(&kind);
                formats_row = formats_row.child(button(
                    SharedString::from(format!("desk-eq-fmt-{index}-{}", kind.label())),
                    kind.label(),
                    on,
                    cx.listener(move |this, _, _, cx| {
                        this.commit_operator_draft();
                        this.dk.operator.toggle_format(index, kind);
                        this.dk.note =
                            format!("{} toggled. This is coverage, not a count.", kind.label());
                        this.finish_operator_edit();
                        cx.notify();
                    }),
                ));
            }
            cards = cards.child(
                panel()
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(self.op_chip(
                                format!("desk-eq-ch-name-{index}"),
                                "Name",
                                &name,
                                OperatorSlot::ChannelName(index),
                                cx,
                            ))
                            .child(self.op_chip(
                                format!("desk-eq-ch-fol-{index}"),
                                "Followers",
                                &followers,
                                OperatorSlot::ChannelFollowers(index),
                                cx,
                            ))
                            .child(button(
                                SharedString::from(format!("desk-eq-role-{index}")),
                                role.label(),
                                role == termy_x::trends_desk::ChannelRole::OwnedTrust,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    this.dk.operator.toggle_role(index);
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                SharedString::from(format!("desk-eq-primary-{index}")),
                                if primary { "Primary" } else { "Make primary" },
                                primary,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    if let Err(error) =
                                        this.dk.operator.set_primary(index, !primary)
                                    {
                                        this.dk.note = error;
                                    } else {
                                        this.finish_operator_edit();
                                    }
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                SharedString::from(format!("desk-eq-ch-del-{index}")),
                                "Remove",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    this.dk.operator.remove_channel(index);
                                    this.dk.note = "Channel removed.".into();
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(muted(if followers.is_empty() {
                        "Followers: no reading".to_string()
                    } else {
                        "Followers: measured, typed by you".to_string()
                    }))
                    .child(formats_row),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-niche".into(),
                        "Niche",
                        &niche,
                        OperatorSlot::Niche,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-offer".into(),
                        "Offer",
                        &offer,
                        OperatorSlot::Offer,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-audience".into(),
                        "One person",
                        &audience,
                        OperatorSlot::Audience,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-hours".into(),
                        "Hours / week",
                        &hours,
                        OperatorSlot::Hours,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-strength",
                        strength.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.commit_operator_draft();
                            let next = this.dk.operator.profile.strength.cycle();
                            this.dk.operator.profile.strength = next;
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-team",
                        team.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.commit_operator_draft();
                            let next = this.dk.operator.profile.team.cycle();
                            this.dk.operator.profile.team = next;
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    )),
            )
            .child(muted(
                "One specific person. Hours blank means no reading. Strength is how you are best.",
            ))
            .child(presets)
            .child(muted(gap_line))
            .child(cards)
            .into_any_element()
    }

    fn operator_outliers(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let board = &self.dk.operator;
        let platform = if self.dk.watch_platform.trim().is_empty() {
            "X".to_string()
        } else {
            self.dk.watch_platform.clone()
        };
        let mut watches = div().flex().flex_col().gap(px(4.0));
        for (index, account) in board.watchlist.iter().enumerate() {
            let handle = account.handle.clone();
            watches = watches.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .items_center()
                    .child(muted(format!(
                        "@{} · {} · {}",
                        account.handle, account.platform, account.url
                    )))
                    .child(button(
                        SharedString::from(format!("desk-eq-watch-del-{index}")),
                        "Remove",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.commit_operator_draft();
                            this.dk.operator.remove_watch(index);
                            this.dk.note = format!(
                                "Removed @{handle} from the watchlist. Nothing was unfollowed."
                            );
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    )),
            );
        }
        let groups = group_topics(&board.outliers);
        let mut group_row = div().flex().flex_wrap().gap(px(8.0));
        for group in &groups {
            let topic = group.topic.clone();
            group_row = group_row.child(button(
                SharedString::from(format!("desk-eq-topic-{}", group.topic)),
                format!("{} · {}", group.topic, group.count),
                false,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    this.dk.angle_topic = topic.clone();
                    this.dk.operator_step = 3;
                    this.dk.note = "Topic copied into the angle. Add what only you can say.".into();
                    cx.notify();
                }),
            ));
        }
        let outlier_len = board.outliers.len();
        let shown = outlier_len.min(12);
        let watch_count = board.watchlist.len();
        let flagged = board.flagged_count();
        let hand_done = board.hand_run;
        let block = hand_run_block(board).unwrap_or("Ready to mark the hand run.");
        let outlier_rows: Vec<_> = board
            .outliers
            .iter()
            .take(12)
            .enumerate()
            .map(|(index, outlier)| {
                let read = read_outlier(outlier);
                let usual = outlier
                    .account_usual
                    .as_ref()
                    .filter(|figure| figure.as_measured().is_some())
                    .map_or(String::new(), |figure| figure.value.to_string());
                let count = outlier
                    .post_count
                    .as_ref()
                    .map_or(String::new(), |figure| figure.value.to_string());
                (
                    index,
                    outlier.account.clone(),
                    outlier.metric.clone(),
                    count,
                    read.reason,
                    outlier.topic.clone(),
                    outlier.url.clone(),
                    usual,
                )
            })
            .collect();
        let mut rows = div().flex().flex_col().gap(px(8.0));
        for (index, account, metric, count, reason, topic, url, usual) in outlier_rows {
            rows = rows.child(
                panel()
                    .child(muted(format!("@{account} · {metric} {count} · {reason}")))
                    .child(muted(url.clone()))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(self.op_chip(
                                format!("desk-eq-ot-{index}"),
                                "Topic",
                                &topic,
                                OperatorSlot::OutlierEditTopic(index),
                                cx,
                            ))
                            .child(self.op_chip(
                                format!("desk-eq-ou-{index}"),
                                "Account usual",
                                &usual,
                                OperatorSlot::OutlierEditUsual(index),
                                cx,
                            ))
                            .child(button(
                                SharedString::from(format!("desk-eq-ocopy-{index}")),
                                "Copy link",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.copy_text(&url, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                SharedString::from(format!("desk-eq-odel-{index}")),
                                "Remove",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    this.dk.operator.remove_outlier(index);
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(format!(
                "Watchlist {watch_count}/10. Flagged {flagged}. A post flags only at 3x a measured account average."
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(button(
                        "desk-eq-platform",
                        format!("Platform: {platform}"),
                        false,
                        cx.listener(|this, _, _, cx| {
                            let current = if this.dk.watch_platform.trim().is_empty() {
                                "X".to_string()
                            } else {
                                this.dk.watch_platform.clone()
                            };
                            let pos = WATCH_PLATFORMS
                                .iter()
                                .position(|item| item.eq_ignore_ascii_case(&current))
                                .unwrap_or(0);
                            this.dk.watch_platform =
                                WATCH_PLATFORMS[(pos + 1) % WATCH_PLATFORMS.len()].to_string();
                            cx.notify();
                        }),
                    ))
                    .child(self.op_chip(
                        "desk-eq-wh".into(),
                        "Handle",
                        &self.dk.watch_handle,
                        OperatorSlot::WatchHandle,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-wu".into(),
                        "Link",
                        &self.dk.watch_url,
                        OperatorSlot::WatchUrl,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-watch-add",
                        "Add to watchlist",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_watch();
                            cx.notify();
                        }),
                    )),
            )
            .child(watches)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-ourl".into(),
                        "Outlier link",
                        &self.dk.outlier_url,
                        OperatorSlot::OutlierUrl,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-otopic".into(),
                        "Topic",
                        &self.dk.outlier_topic,
                        OperatorSlot::OutlierTopic,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-ocount".into(),
                        "Post number",
                        &self.dk.outlier_count,
                        OperatorSlot::OutlierCount,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-ousual".into(),
                        "Account usual",
                        &self.dk.outlier_usual,
                        OperatorSlot::OutlierUsual,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-outlier-add",
                        "Save outlier",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_outlier();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-vault",
                        "Pull swipe file",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_import_vault();
                            cx.notify();
                        }),
                    )),
            )
            .child(muted(
                "Digits only, like 12000. Leave the usual blank if you have not read it. That post stays unflagged.",
            ))
            .child(group_row)
            .child(rows)
            .child(if outlier_len > shown {
                muted(format!(
                    "Showing {shown} of {outlier_len}. The rest stay saved."
                ))
            } else {
                muted("")
            })
            .child(muted(block))
            .child(button(
                "desk-eq-hand",
                if hand_done {
                    "Hand run done"
                } else {
                    "Mark the hand run"
                },
                hand_done,
                cx.listener(|this, _, _, cx| {
                    this.commit_operator_draft();
                    match this.dk.operator.mark_hand_run() {
                        Ok(()) => {
                            this.dk.note =
                                "Hand run saved. The Sunday check stays off until you say OK."
                                    .into();
                            this.finish_operator_edit();
                        }
                        Err(error) => this.dk.note = error,
                    }
                    cx.notify();
                }),
            ))
            .into_any_element()
    }

    fn operator_angles(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let angle_id = self.operator_angle_id();
        let selected = angle_id.as_deref().and_then(|id| {
            self.dk
                .operator
                .angles
                .iter()
                .find(|angle| angle.id == id)
                .cloned()
        });
        let mut list = div().flex().flex_wrap().gap(px(8.0));
        for angle in &self.dk.operator.angles {
            let id = angle.id.clone();
            let on = angle_id.as_deref() == Some(angle.id.as_str());
            list = list.child(button(
                SharedString::from(format!("desk-eq-ang-{}", angle.id)),
                clip_head(&angle.topic, 32),
                on,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    this.dk.operator_angle = id.clone();
                    cx.notify();
                }),
            ));
        }
        let mut block = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(
                "Favor a how-to, a beginner guide, or a step by step. The funnel is the job of the post.",
            ))
            .child(list)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-atopic".into(),
                        "New topic",
                        &self.dk.angle_topic,
                        OperatorSlot::AngleTopic,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-aonly".into(),
                        "Only I",
                        &self.dk.angle_only,
                        OperatorSlot::AngleOnly,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-aproof",
                        self.dk.angle_proof.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.dk.angle_proof = this.dk.angle_proof.cycle();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-afunnel",
                        self.dk.angle_funnel.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.dk.angle_funnel = this.dk.angle_funnel.cycle();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-ashape",
                        self.dk.angle_shape.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.dk.angle_shape = this.dk.angle_shape.cycle();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-aadd",
                        "Add angle",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_angle();
                            cx.notify();
                        }),
                    )),
            );
        if let Some(angle) = selected {
            let id = angle.id.clone();
            let topic = angle.topic.clone();
            let only = angle.only_i.clone();
            let proof = angle.proof.label();
            let funnel = angle.funnel.label();
            let shape = angle.shape.label();
            let remove_id = id.clone();
            let ideas_id = id.clone();
            let write_id = id.clone();
            block = block.child(
                panel()
                    .child(muted(format!("{shape} · {proof} · {funnel}")))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(self.op_chip(
                                "desk-eq-sel-topic".into(),
                                "Topic",
                                &topic,
                                OperatorSlot::SelectedTopic,
                                cx,
                            ))
                            .child(self.op_chip(
                                "desk-eq-sel-only".into(),
                                "Only I",
                                &only,
                                OperatorSlot::SelectedOnly,
                                cx,
                            ))
                            .child(button(
                                "desk-eq-sel-proof",
                                proof,
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    if let Some(angle) = this.dk.operator.angle_mut(&id) {
                                        angle.proof = angle.proof.cycle();
                                    }
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                "desk-eq-sel-funnel",
                                funnel,
                                false,
                                cx.listener({
                                    let id = remove_id.clone();
                                    move |this, _, _, cx| {
                                        this.commit_operator_draft();
                                        if let Some(angle) = this.dk.operator.angle_mut(&id) {
                                            angle.funnel = angle.funnel.cycle();
                                        }
                                        this.finish_operator_edit();
                                        cx.notify();
                                    }
                                }),
                            ))
                            .child(button(
                                "desk-eq-sel-shape",
                                shape,
                                false,
                                cx.listener({
                                    let id = ideas_id;
                                    move |this, _, _, cx| {
                                        this.commit_operator_draft();
                                        if let Some(angle) = this.dk.operator.angle_mut(&id) {
                                            angle.shape = angle.shape.cycle();
                                        }
                                        this.finish_operator_edit();
                                        cx.notify();
                                    }
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(button(
                                "desk-eq-to-ideas",
                                "Add to Ideas",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.dk.operator_angle = write_id.clone();
                                    this.operator_send_angle_to_ideas();
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                "desk-eq-to-write",
                                "Draft in Write",
                                true,
                                cx.listener({
                                    let id = remove_id.clone();
                                    move |this, _, _, cx| {
                                        this.dk.operator_angle = id.clone();
                                        let angle = this
                                            .dk
                                            .operator
                                            .angles
                                            .iter()
                                            .find(|angle| angle.id == id)
                                            .cloned();
                                        if let Some(angle) = angle {
                                            let package =
                                                this.dk.operator.package_for(&angle.id).cloned();
                                            let text = studio_seed(&angle, package.as_ref());
                                            let topic = angle.topic;
                                            this.open_operator_draft(&text, &topic, false, cx);
                                        }
                                    }
                                }),
                            ))
                            .child(button(
                                "desk-eq-ang-del",
                                "Remove angle",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    this.dk.operator.remove_angle(&remove_id);
                                    this.dk.operator_angle.clear();
                                    this.dk.note = "Angle removed.".into();
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        block.into_any_element()
    }

    fn operator_package(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let Some(angle_id) = self.operator_angle_id() else {
            return muted("Add an angle first. Packaging hangs off an angle.").into_any_element();
        };
        let Some(package) = self.dk.operator.package_for(&angle_id).cloned() else {
            let id = angle_id;
            return div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(muted(
                    "5 titles, one image line, 3 hooks, a promise, and a CTA matched to the funnel.",
                ))
                .child(button(
                    "desk-eq-pack-start",
                    "Start the package",
                    true,
                    cx.listener(move |this, _, _, cx| {
                        this.commit_operator_draft();
                        match this.dk.operator.ensure_package(&id) {
                            Ok(()) => {
                                this.dk.note = "Package started. Fill it in your words.".into();
                                this.finish_operator_edit();
                            }
                            Err(error) => this.dk.note = error,
                        }
                        cx.notify();
                    }),
                ))
                .into_any_element();
        };
        let mut titles = div().flex().flex_wrap().gap(px(8.0));
        for index in 0..package.titles.len() {
            let value = package.titles.get(index).cloned().unwrap_or_default();
            titles = titles.child(self.op_chip(
                format!("desk-eq-title-{index}"),
                &format!("Title {}", index + 1),
                &value,
                OperatorSlot::Title(index),
                cx,
            ));
        }
        let mut hooks = div().flex().flex_wrap().gap(px(8.0));
        for index in 0..package.hooks.len() {
            let value = package.hooks.get(index).cloned().unwrap_or_default();
            hooks = hooks.child(self.op_chip(
                format!("desk-eq-hook-{index}"),
                &format!("Hook {}", index + 1),
                &value,
                OperatorSlot::Hook(index),
                cx,
            ));
        }
        let mut triggers = div().flex().flex_wrap().gap(px(8.0));
        for (key, label) in TRIGGER_KEYS {
            let on = package.triggers.get(key);
            let key = *key;
            triggers = triggers.child(button(
                SharedString::from(format!("desk-eq-trig-{key}")),
                *label,
                on,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    if let Some(id) = this.operator_angle_id()
                        && let Some(package) = this.dk.operator.package_mut(&id)
                    {
                        package.triggers.toggle(key);
                    }
                    this.finish_operator_edit();
                    cx.notify();
                }),
            ));
        }
        let image_live = if self.field == Some(Field::OperatorLine)
            && self.dk.operator_slot == Some(OperatorSlot::Image)
        {
            self.dk.operator_draft.as_str()
        } else {
            package.image_brief.as_str()
        };
        let words = image_brief_words(image_live);
        let image_line = if image_brief_ok(image_live) {
            format!("Image line: {words} words. One concept, readable on a phone.")
        } else if words == 0 {
            "Image line is empty. Five words or fewer, one concept.".to_string()
        } else {
            format!("Image line is {words} words. Cut it to 5 or fewer.")
        };
        let stack = package.triggers.stacked();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(format!(
                "Triggers stacked: {stack}. Two or more is the target. {}.",
                if package.is_ready() {
                    "This package is filled"
                } else {
                    "Still open"
                }
            )))
            .child(titles)
            .child(self.op_chip(
                "desk-eq-image".into(),
                "Image line",
                &package.image_brief,
                OperatorSlot::Image,
                cx,
            ))
            .child(muted(image_line))
            .child(muted(image_attention_line(image_live)))
            .child(hooks)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-promise".into(),
                        "Promise",
                        &package.promise,
                        OperatorSlot::Promise,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-cta".into(),
                        "CTA",
                        &package.cta,
                        OperatorSlot::Cta,
                        cx,
                    )),
            )
            .child(triggers)
            .into_any_element()
    }

    fn operator_presentation(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let Some(angle_id) = self.operator_angle_id() else {
            return muted("Add an angle, then check the draft.").into_any_element();
        };
        let Some(package) = self.dk.operator.package_for(&angle_id) else {
            return muted("Start the package first. The checks sit on it.").into_any_element();
        };
        let seed = self
            .dk
            .operator
            .angles
            .iter()
            .find(|angle| angle.id == angle_id)
            .map_or(String::new(), |angle| studio_seed(angle, Some(package)));
        let read = presentation_read(&seed);
        let mut checks = div().flex().flex_col().gap(px(6.0));
        for (key, label) in PRESENTATION_KEYS {
            let on = package.presentation.get(key);
            let key = *key;
            checks = checks.child(button(
                SharedString::from(format!("desk-eq-pres-{key}")),
                format!("{} {}", if on { "Yes" } else { "Not yet" }, label),
                on,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    if let Some(id) = this.operator_angle_id()
                        && let Some(package) = this.dk.operator.package_mut(&id)
                    {
                        package.presentation.toggle(key);
                    }
                    this.finish_operator_edit();
                    cx.notify();
                }),
            ));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(
                "Tick these yourself. The line under them is a read of the draft, not a measurement, and it does not tick the boxes.",
            ))
            .child(checks)
            .child(muted(read.line(seed.trim().is_empty())))
            .into_any_element()
    }

    fn operator_team(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let mut rows = div().flex().flex_col().gap(px(8.0));
        for row in &self.dk.operator.skills {
            let kind = row.kind;
            let plan = row.plan;
            rows = rows.child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .items_center()
                    .child(muted(kind.label()))
                    .child(button(
                        SharedString::from(format!("desk-eq-skill-{}", kind.label())),
                        plan.label(),
                        plan != termy_x::trends_desk::SkillPlan::Learn,
                        cx.listener(move |this, _, _, cx| {
                            this.commit_operator_draft();
                            this.dk.operator.cycle_skill(kind);
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    )),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(
                "Learn, hire, or already covered. Clicking any row marks the audit looked-at. Learn is a real answer.",
            ))
            .child(muted(SCALE_NOTE))
            .child(rows)
            .into_any_element()
    }

    fn operator_sunday(&self, show_blocks: bool, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let weekly = self.dk.operator.weekly_ok;
        let ending = self
            .operator_week_ending()
            .unwrap_or_else(|| "no date yet".into());
        let versions = self
            .dk
            .operator
            .latest_review()
            .map_or(Vec::new(), |review| review.versions.clone());
        let week_for_guess = self.operator_week_ending().unwrap_or_default();
        let mut version_row = div().flex().flex_col().gap(px(6.0));
        for (index, version) in versions.iter().enumerate() {
            let text = version.clone();
            version_row = version_row.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(muted(format!("Draft {} (not a result): {text}", index + 1)))
                    .child(button(
                        SharedString::from(format!("desk-eq-ver-{index}")),
                        "Open in Write",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.open_operator_draft(&text, "winner", true, cx);
                        }),
                    )),
            );
        }
        let guesses = self
            .dk
            .operator
            .latest_review()
            .map_or(Vec::new(), |review| review.guesses.clone());
        let mut guess_row = div().flex().flex_col().gap(px(4.0));
        for (index, guess) in guesses.iter().enumerate() {
            let ending = week_for_guess.clone();
            guess_row = guess_row.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .items_center()
                    .child(muted(guess.clone()))
                    .child(button(
                        SharedString::from(format!("desk-eq-guess-del-{index}")),
                        "Remove guess",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.commit_operator_draft();
                            this.dk.operator.remove_guess(&ending, index);
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    )),
            );
        }
        let mut page = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(format!(
                "Week ending {ending}. The Sunday check is a button. It does not run by itself and it does not post."
            )))
            .child(button(
                "desk-eq-weekly",
                if weekly {
                    "Sunday check is on"
                } else {
                    "OK, check this on Sunday"
                },
                weekly,
                cx.listener(|this, _, _, cx| {
                    this.commit_operator_draft();
                    match this.dk.operator.allow_weekly() {
                        Ok(()) => {
                            this.dk.note =
                                "Sunday check is a button you press. Nothing will post.".into();
                            this.finish_operator_edit();
                        }
                        Err(error) => this.dk.note = error,
                    }
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-eq-read",
                "Read this week's numbers",
                false,
                cx.listener(|this, _, _, cx| {
                    this.operator_read_week();
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-win".into(),
                        "Winning topic (your call)",
                        &self.dk.operator.latest_review().map_or(String::new(), |review| {
                            review.winning_topic.clone()
                        }),
                        OperatorSlot::WinningTopic,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-guess".into(),
                        "Guess",
                        &self.dk.guess_line,
                        OperatorSlot::Guess,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-guess-add",
                        "Add guess",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_guess();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-versions",
                        "Draft 5 versions",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_draft_versions();
                            cx.notify();
                        }),
                    )),
            )
            .child(guess_row)
            .child(version_row);
        if show_blocks {
            page = page.child(self.operator_review_blocks());
        }
        page.into_any_element()
    }

    fn signal_reference(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let open = self.dk.show_signals;
        let mut card = panel()
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(AC_GOLD))
                    .child("REFERENCE WEIGHTS"),
            )
            .child(muted(SOURCE_LABEL))
            .child(muted(like_gap_line()))
            .child(button(
                "desk-eq-signals",
                if open {
                    "Hide the reference table"
                } else {
                    "Show the reference table"
                },
                open,
                cx.listener(|this, _, _, cx| {
                    this.dk.show_signals = !this.dk.show_signals;
                    cx.notify();
                }),
            ));
        if open {
            for line in signal_rows() {
                card = card.child(muted(line));
            }
        }
        card.into_any_element()
    }

    pub(crate) fn operator_view(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let step = self.operator_open_step();
        let cols = operator_columns(width);
        let factors = equation_factors(&self.dk.operator);
        let confirm = self.dk.pending_confirm == Some(LoopConfirm::ResetOperator);
        let audience = self.dk.operator.profile.audience.trim();
        let mut rail = div().flex().flex_col().gap(px(6.0));
        if cols == 1 {
            rail = div().flex().flex_wrap().gap(px(6.0));
        }
        for info in STEPS {
            let index = info.index;
            let ready = step_ready(&self.dk.operator, index);
            let mark = if ready { "✓" } else { "○" };
            rail = rail.child(button(
                SharedString::from(format!("desk-eq-step-{index}")),
                format!("{mark} {}. {}", index, info.title),
                step == index,
                cx.listener(move |this, _, _, cx| {
                    this.set_operator_step(index);
                    cx.notify();
                }),
            ));
        }
        let body = match step {
            1 => self.operator_channels(cx),
            2 => self.operator_outliers(cx),
            3 => self.operator_angles(cx),
            4 => self.operator_package(cx),
            5 => self.operator_presentation(cx),
            6 => self.operator_team(cx),
            _ => self.operator_sunday(cols < 3, cx),
        };
        let detail = STEPS
            .iter()
            .find(|info| info.index == step)
            .map_or("", |info| info.detail);
        let work = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .flex_1()
            .min_w(px(0.0))
            .child(muted(detail))
            .child(body);
        let columns = if cols == 1 {
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(rail)
                .child(work)
                .into_any_element()
        } else if cols >= 3 {
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(12.0))
                .child(rail.w(px(220.0)))
                .child(work)
                .child(
                    div()
                        .w(px(380.0))
                        .flex_shrink_0()
                        .child(self.operator_review_blocks()),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(12.0))
                .child(rail.w(px(220.0)))
                .child(work)
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(heading("Equation · weekly operator"))
            .child(muted(EQUATION))
            .child(muted(APPROVAL_LINE))
            .child(muted(ROI_RULE))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(factors.line()),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(measured_headline(&self.dk.operator)),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(guess_headline(&self.dk.operator)),
            )
            .child(self.signal_reference(cx))
            .child(muted(if audience.is_empty() {
                "No person yet. Step 1 asks for one.".to_string()
            } else {
                format!("For {audience}.")
            }))
            .child(muted(next_action(&self.dk.operator).line))
            .child(div().flex().flex_wrap().gap(px(8.0)).child(button(
                "desk-eq-reset",
                if confirm {
                    "Confirm reset?"
                } else {
                    "Reset equation"
                },
                confirm,
                cx.listener(|this, _, _, cx| {
                    if this.dk.pending_confirm == Some(LoopConfirm::ResetOperator) {
                        this.dk.pending_confirm = None;
                        this.dk.operator = termy_x::trends_desk::OperatorBoard::default();
                        this.dk.operator_angle.clear();
                        this.dk.operator_draft.clear();
                        this.dk.operator_slot = None;
                        this.field = None;
                        this.dk.note = "Equation reset. Nothing was posted.".into();
                        this.finish_operator_edit();
                    } else {
                        this.dk.pending_confirm = Some(LoopConfirm::ResetOperator);
                        this.dk.note = "Click Confirm reset? again to wipe the equation.".into();
                    }
                    cx.notify();
                }),
            )))
            .children((!self.dk.note.is_empty()).then(|| {
                div()
                    .text_size(px(13.0))
                    .whitespace_normal()
                    .text_color(rgb(AC_GOLD))
                    .child(self.dk.note.clone())
            }))
            .child(columns)
            .into_any_element()
    }
}
