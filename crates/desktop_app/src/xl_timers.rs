//! The desk's always-on timers: the caret blink and the hourly Ignition
//! capture. Split out of `trends_desk/mod.rs` to keep that file within its
//! line budget; both only touch existing `TrendsDesk` fields and methods.

use gpui_kit::Context;

use super::TrendsDesk;

impl TrendsDesk {
    /// Flip the caret's blink phase while an editor is open. Repaints only
    /// when it matters: no notify at all while no text field has focus.
    pub(crate) fn spawn_blink(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(
                        crate::xl_reply_text::CARET_BLINK_MS,
                    ))
                    .await;
                let _ = this.update(cx, |desk, cx| {
                    let editor_active = desk.field.is_some()
                        || desk.popout.as_ref().is_some_and(|pop| pop.open)
                        // A running publish needs its ticking status line.
                        || desk.studio.publishing;
                    if editor_active {
                        desk.caret_blink_on = !desk.caret_blink_on;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// Hourly metric capture plus a brief refresh, so "did it work" fills in
    /// while the window stays open. The first capture happens in
    /// `refresh_ignition` on open.
    pub(crate) fn spawn_ignition_capture(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(60 * 60))
                    .await;
                let _ = this.update(cx, |desk, cx| {
                    desk.refresh_ignition(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
