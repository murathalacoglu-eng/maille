//! Send-time classification. A pending choice belongs to this composer, not the account.
use super::*;
use crate::classification::Labels;

#[derive(Clone, Copy)]
pub(super) struct MarkingQuestion {
    level: u8,
    at: Option<i64>,
}

fn from_message(labels: &Labels, blocks: &[Block], html: Option<&str>) -> Option<u8> {
    let read = |parts: &[Block]| parts.iter().find_map(|block| labels.detect(&block.text));
    read(blocks).or_else(|| html.and_then(|h| read(&maille_core::rich::from_html(h))))
}

impl Composer {
    pub(super) fn sync_marking(
        &mut self,
        current: &str,
        settings: &crate::settings::Settings,
    ) -> &crate::settings::MarkingPolicy {
        let id = self.account.as_deref().unwrap_or(current);
        let policy = settings.marking_for(id);
        if !self
            .marking_policy
            .as_ref()
            .is_some_and(|(last, saved)| last == id && saved == &policy)
        {
            self.marking = None;
            self.marking_question = None;
            self.marking_org.clone_from(&policy.org);
            self.marking_labels = Labels::new(&policy.labels);
            self.marking_policy = Some((id.to_owned(), policy));
        }
        &self.marking_policy.as_ref().unwrap().1
    }
}

impl Maille {
    pub(super) fn inherit_marking(&self, source: &Source, labels: &Labels) -> Option<u8> {
        from_message(labels, &source.body, source.html.as_deref()).or_else(|| {
            // The reply may have trimmed the quote. Look only in the same account and thread.
            let owner = source.account.as_deref().unwrap_or(&self.account_id);
            let row = self
                .mails
                .get(self.row_of(source.thread.as_deref()?, owner)?)?;
            row.earlier
                .iter()
                .find_map(|m| from_message(labels, &m.blocks, m.html.as_deref()))
        })
    }

    /// Synchronize changes made in Settings even if the writer was already open.
    pub(in crate::app) fn prepare_marking(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(c) = &mut self.compose else {
            return true;
        };
        if c.attaching_messages != 0 {
            cx.notify();
            return true;
        }
        let policy = c.sync_marking(&self.account_id, &self.settings);
        let inherit = policy.level > 0 && policy.inherit;
        if inherit && c.marking.is_none() {
            c.marking = c
                .answered
                .as_ref()
                .and_then(|s| from_message(&c.marking_labels, &s.body, s.html.as_deref()))
                .or_else(|| c.quoted.as_deref().and_then(|s| c.marking_labels.detect(s)));
        }
        false
    }

    pub(in crate::app) fn request_marking(
        &mut self,
        at: Option<i64>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(c) = &mut self.compose else {
            return true;
        };
        let level = c.sync_marking(&self.account_id, &self.settings).level;
        if level == 0 || c.marking.is_some() {
            return false;
        }
        c.marking_question = Some(MarkingQuestion {
            level: level.min(5),
            at,
        });
        c.error = None;
        c.suggest = None;
        self.compose_ask = true;
        self.sync_suggestions(cx);
        self.pending_focus = Some(self.ask_focus.clone());
        cx.notify();
        true
    }

    pub(super) fn cancel_marking(&mut self, cx: &mut Context<Self>) {
        let Some(c) = &mut self.compose else { return };
        if c.marking_question.take().is_none() {
            return;
        }
        self.compose_ask = false;
        let back = self
            .ask_return
            .take()
            .or_else(|| {
                if c.rich {
                    None
                } else {
                    c.lines.first().map(|line| line.read(cx).focus_handle(cx))
                }
            })
            .unwrap_or_else(|| self.editor_focus.clone());
        c.focus_body = back == self.editor_focus && c.rich;
        self.pending_focus = Some(back);
        cx.notify();
    }

    fn confirm_marking(&mut self, cx: &mut Context<Self>) {
        let Some(c) = &mut self.compose else { return };
        let Some(q) = c.marking_question.take() else {
            return;
        };
        self.compose_ask = false;
        self.ask_return = None;
        c.marking = Some(q.level);
        self.composer_changed(cx);
        match q.at {
            Some(at) => self.schedule_send(at, cx),
            None => self.send_mail(cx),
        }
    }

    pub(super) fn marking_dialog(
        &self,
        c: &Composer,
        q: MarkingQuestion,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let send = if q.at.is_some() {
            t!("compose-send-later")
        } else {
            t!("compose-send")
        };
        let choices = [1u8, 2, 3, 4, 5, 0]
            .into_iter()
            .map(|level| {
                let selected = level == q.level;
                let label: SharedString = c
                    .marking_labels
                    .caption(&c.marking_org, level)
                    .map(Into::into)
                    .unwrap_or_else(|| t!("compose-marking-none"));
                let ink = if level == 0 {
                    t.text2
                } else if t.dark {
                    if level >= 4 { t.error } else { t.text }
                } else {
                    crate::theme::c(crate::classification::color(level), 1.)
                };
                div()
                    .id(("marking-level", level as usize))
                    .flex()
                    .items_center()
                    .gap(dp(9.))
                    .w_full()
                    .px(dp(10.))
                    .py(dp(6.))
                    .rounded(dp(5.))
                    .cursor_pointer()
                    .border_1()
                    .border_color(if selected { t.violet } else { t.border })
                    .bg(if selected { t.selected } else { t.raised })
                    .text_color(ink)
                    .text_size(dp(12.))
                    .a11y_button(label.clone())
                    .child(
                        div()
                            .w(dp(18.))
                            .text_color(t.text2)
                            .child(level.to_string()),
                    )
                    .child(div().flex_1().min_w(dp(0.)).child(label))
                    .when(selected, |d| d.child("✓"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = this
                            .compose
                            .as_mut()
                            .and_then(|c| c.marking_question.as_mut())
                        {
                            p.level = level;
                            cx.notify();
                        }
                    }))
            })
            .collect::<Vec<_>>();
        div()
            .id("compose-classification")
            .absolute()
            .inset_0()
            .bg(t.scrim)
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(dp(8.))
            .role(gpui::Role::AlertDialog)
            .aria_label(t!("compose-marking-title"))
            .aria_description(t!("compose-marking-detail"))
            .track_focus(&self.ask_focus)
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| {
                cx.stop_propagation();
                if e.keystroke.modifiers.modified() {
                    return;
                }
                match e.keystroke.key.as_str() {
                    "escape" => this.cancel_marking(cx),
                    "enter" => this.confirm_marking(cx),
                    key => {
                        if let Some(q) = this
                            .compose
                            .as_mut()
                            .and_then(|c| c.marking_question.as_mut())
                        {
                            q.level = match key {
                                "down" | "right" | "tab" => (q.level + 1) % 6,
                                "up" | "left" => (q.level + 5) % 6,
                                _ => key
                                    .parse::<u8>()
                                    .ok()
                                    .filter(|n| *n <= 5)
                                    .unwrap_or(q.level),
                            };
                            cx.notify();
                        }
                    }
                }
            }))
            .child(
                div()
                    .id("classification-card")
                    .w(dp(460.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .rounded(dp(12.))
                    .bg(t.raised)
                    .p(dp(16.))
                    .border_1()
                    .border_color(t.border)
                    .child(title_text(&t!("compose-marking-title"), 17., t.text))
                    .child(meta(t!("compose-marking-detail"), t.text2))
                    .child(
                        div()
                            .mt(dp(10.))
                            .flex()
                            .flex_col()
                            .gap(dp(4.))
                            .children(choices),
                    )
                    .child(
                        div()
                            .mt(dp(12.))
                            .flex()
                            .flex_wrap()
                            .justify_end()
                            .gap(dp(8.))
                            .child(
                                button(t, ButtonKind::Secondary, &t!("compose-cancel"), None)
                                    .id("marking-cancel")
                                    .a11y_button(t!("compose-cancel"))
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.cancel_marking(cx)),
                                    ),
                            )
                            .child(
                                button(t, ButtonKind::Primary, &send, None)
                                    .id("marking-confirm")
                                    .a11y_button(send.clone())
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.confirm_marking(cx)),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
}
