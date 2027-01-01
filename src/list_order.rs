use super::*;
use crate::sidebar_prefs::ListSort;

impl ListSort {
    fn label(self) -> SharedString {
        match self {
            Self::Date => t!("list-sort-date"),
            Self::Sender => t!("color-rules-field-sender"),
            Self::Subject => t!("compose-subject"),
            Self::Attachments => t!("list-row-attachments-a11y"),
        }
    }
}

impl Maille {
    pub(super) fn office_list(&self) -> bool {
        self.sidebar_prefs.quick_folders
            && !self.in_files()
            && !self.in_drafts()
            && !self.in_scheduled()
            && !self.in_screener()
    }

    // Sort row indices, never the underlying mailbox: the reader, selection,
    // pending moves and drag targets all refer to the original row indices.
    pub(in crate::app) fn order_mail(&self, rows: &mut [usize]) {
        if !self.office_list() {
            return;
        }
        let prefs = self.sidebar_prefs;
        let newest = |&i: &usize| {
            (
                self.mails[i].age.rank(),
                std::cmp::Reverse(self.mails[i].timestamp_ms),
            )
        };
        match prefs.sort {
            ListSort::Date => {
                if !rows.is_sorted_by_key(newest) {
                    rows.sort_by_key(newest);
                }
                if prefs.reversed {
                    rows.reverse();
                }
            }
            ListSort::Attachments => rows.sort_by_key(|&i| {
                (
                    Attached::of(&self.mails[i]).any() == prefs.reversed,
                    newest(&i),
                )
            }),
            ListSort::Sender | ListSort::Subject => {
                let key = |&i: &usize| {
                    let m = &self.mails[i];
                    let label = if prefs.sort == ListSort::Sender {
                        m.shown_sender(false)
                    } else {
                        m.shown_subject()
                    };
                    label.trim().to_lowercase()
                };
                if prefs.reversed {
                    rows.sort_by_cached_key(|i| (std::cmp::Reverse(key(i)), newest(i)));
                } else {
                    rows.sort_by_cached_key(|i| (key(i), newest(i)));
                }
            }
        }
    }

    pub(in crate::app) fn date_hidden(&self, i: usize) -> bool {
        self.office_list()
            && self.sidebar_prefs.sort == ListSort::Date
            && self.folded_dates.contains(&self.mails[i].age)
            && self.section_at(i) == Section::Rest
    }

    fn change_order(&mut self, by: ListSort, reversed: bool, cx: &mut Context<Self>) {
        self.sort_menu = false;
        self.folded_dates.clear();
        self.forget_made_groups();
        self.list_scroll.set_offset(Default::default());
        let mut prefs = self.sidebar_prefs;
        prefs.sort = by;
        prefs.reversed = reversed;
        self.set_sidebar_prefs(prefs, cx);
    }

    pub(super) fn order_bar(&self, t: &Theme, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let sort = self.sidebar_prefs.sort;
        let reversed = self.sidebar_prefs.reversed;
        let accent = if t.dark || t.heightened {
            t.accent_text
        } else {
            crate::theme::c(0x0067b8, 1.)
        };
        let hover = t.hover;
        let mut tabs = div()
            .id("list-filters")
            .flex()
            .min_w(dp(0.))
            .role(gpui::Role::TabList)
            .aria_label(t!("list-filters-a11y"))
            .gap(dp(12.));
        for (id, unread, title) in [
            ("filter-all", false, t!("list-filter-all")),
            ("filter-unread", true, t!("list-filter-unread")),
        ] {
            let active = self.unread_only == unread;
            tabs = tabs.child(
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .role(gpui::Role::Tab)
                    .aria_label(title.clone())
                    .aria_selected(active)
                    .when(unread && count > 0, |d| d.aria_value(count.to_string()))
                    .flex()
                    .items_center()
                    .min_w(dp(0.))
                    .px(dp(2.))
                    .h(dp(35.))
                    .cursor_pointer()
                    .text_size(dp(14.))
                    .text_color(if active { accent } else { t.text2 })
                    .when(active, |d| d.border_b_2().border_color(accent))
                    .hover(move |s| s.bg(hover))
                    .child(div().min_w(dp(0.)).truncate().child(title))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_unread_only(unread, cx))),
            );
        }
        let direction = match (sort, reversed) {
            (ListSort::Date, false) => t!("list-sort-newest"),
            (ListSort::Date, true) => t!("list-sort-oldest"),
            _ => t!("list-sort-reverse"),
        };
        let opened = self.sort_menu;
        let order = div()
            .id("sort-options")
            .debug_selector(|| "sort-options".into())
            .role(gpui::Role::Button)
            .aria_label(sort.label())
            .aria_expanded(self.sort_menu)
            .relative()
            .flex()
            .min_w(dp(0.))
            .gap(dp(4.))
            .items_center()
            .cursor_pointer()
            .h(dp(31.))
            .px(dp(5.))
            .hover(move |s| s.bg(hover))
            .text_size(dp(12.))
            .text_color(t.text2)
            .child(div().min_w(dp(0.)).truncate().child(sort.label()))
            .child(icon("down", 14., t.text2))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.sort_menu = !opened;
                cx.notify();
            }));
        let reverse = div()
            .id("reverse-sort")
            .debug_selector(|| "reverse-sort".into())
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, direction, "")
            .cursor_pointer()
            .size(dp(28.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .hover(move |s| s.bg(hover))
            .child(icon(
                if reversed { "arrow-down" } else { "arrow-up" },
                16.,
                t.text,
            ))
            .on_click(cx.listener(move |this, _, _, cx| this.change_order(sort, !reversed, cx)));
        let menu = self.sort_menu.then(|| {
            let mut choices = div()
                .id("mail-order-choices")
                .role(gpui::Role::Menu)
                .absolute()
                .right_0()
                .top(dp(32.))
                .w(dp(174.))
                .flex()
                .flex_col()
                .p(dp(4.))
                .rounded(dp(5.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border_strong)
                .shadow(super::super::menus::popup_shadows(t))
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.sort_menu = false;
                    cx.notify();
                }));
            for (i, by) in [
                ListSort::Date,
                ListSort::Sender,
                ListSort::Subject,
                ListSort::Attachments,
            ]
            .into_iter()
            .enumerate()
            {
                choices = choices.child(
                    div()
                        .id(("mail-order", i))
                        .debug_selector(move || format!("mail-order-{i}"))
                        .role(gpui::Role::MenuItem)
                        .aria_label(by.label())
                        .flex()
                        .items_center()
                        .gap(dp(6.))
                        .px(dp(8.))
                        .h(dp(32.))
                        .cursor_pointer()
                        .text_color(t.text)
                        .hover(move |s| s.bg(hover))
                        .child(
                            div()
                                .size(dp(16.))
                                .when(by == sort, |d| d.child(icon("check", 16., accent))),
                        )
                        .child(by.label())
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.change_order(by, false, cx)),
                        ),
                );
            }
            gpui::deferred(choices)
        });
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(36.))
            .pl(dp(24.))
            .pr(dp(18.))
            .border_b_1()
            .border_color(t.border)
            .child(tabs)
            .child(div().flex_1().min_w(dp(4.)))
            .child(
                div()
                    .id("order-picker")
                    .relative()
                    .flex()
                    .items_center()
                    .min_w(dp(0.))
                    .child(order)
                    .child(reverse)
                    .children(menu),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::app_tests::signed_in;
    use maille_core::testing::Fake;

    #[test]
    fn outlook_order_reverses_dates_regroups_and_sorts_the_keyboard_stops() {
        let fake = Fake::new("me@example.com");
        fake.add_message("abc", "alice", &["INBOX"], 1000);
        fake.add_message("zyx", "zara", &["INBOX", "UNREAD"], 2000);
        let mut app = gpui::TestAppContext::single();
        let (_one, n, cx) = signed_in(&mut app, fake);
        cx.simulate_resize(gpui::size(px(1366.), px(768.)));
        n.update(cx, |m, cx| {
            m.sidebar_prefs.quick_folders = true;
            m.mails[0].age = Age::Today;
            m.mails[1].age = Age::Yesterday;
            m.mails[0].timestamp_ms = 2000;
            m.mails[1].timestamp_ms = 1000;
            m.change_order(ListSort::Date, false, cx);
            assert_eq!(m.shown_rows(), vec![0, 1]);
        });
        cx.run_until_parked();
        let click = |id: &'static str, cx: &mut gpui::VisualTestContext| {
            let bounds = cx.debug_bounds(id).expect(id);
            cx.simulate_click(bounds.center(), gpui::Modifiers::none());
            cx.run_until_parked();
        };
        click("reverse-sort", cx);
        n.read_with(cx, |m, _| {
            assert_eq!(m.shown_rows(), vec![1, 0]);
            assert_eq!(m.stops().slots, vec![Slot::Row(1), Slot::Row(0)]);
            assert_eq!(
                m.list_slots(&m.shown_rows())[0],
                Slot::Header(Age::Yesterday)
            );
        });
        click("list-heading-Yesterday", cx);
        n.read_with(cx, |m, _| {
            assert!(!m.list_slots(&m.shown_rows()).contains(&Slot::Row(1)))
        });
        click("list-heading-Yesterday", cx);
        click("sort-options", cx);
        click("mail-order-2", cx);
        n.read_with(cx, |m, _| {
            assert_eq!(m.sidebar_prefs.sort, ListSort::Subject);
            assert!(m.folded_dates.is_empty());
            let shown = m.shown_rows();
            assert!(
                m.mails[shown[0]].shown_subject().to_lowercase()
                    <= m.mails[shown[1]].shown_subject().to_lowercase()
            );
            assert_eq!(
                m.list_slots(&shown),
                shown.into_iter().map(Slot::Row).collect::<Vec<_>>()
            );
        });
        click("filter-unread", cx);
        n.read_with(cx, |m, _| assert!(m.unread_only));
    }
}
