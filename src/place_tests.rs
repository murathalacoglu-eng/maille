//! The list keeps its place: a check for new mail, whenever it comes, neither shortens the
//! list as far as it was scrolled nor moves what is on screen (in GPUI's test app, with
//! servers in memory, as `app_tests`).

use super::app_tests::{downloaded, launched_after, launched_with, left_on_all_inboxes, rows};
use super::*;
use maille_core::testing::Fake;

/// A server with `count` conversations in the inbox, a minute apart: `{name}0` the newest.
fn inbox_of(email: &str, name: &str, count: usize) -> Arc<Fake> {
    let fake = Fake::new(email);
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..count {
        let at = now - (i as i64 + 1) * 60_000;
        fake.add(Fake::thread(&format!("{name}{i}"), &["INBOX"], at));
    }
    fake
}

/// `{name}0` to `{name}{count - 1}`.
fn named(name: &str, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{name}{i}")).collect()
}

/// New mail, which the change feed tells of.
fn arrives(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, fake: &Fake, id: &str) {
    downloaded(maille, cx);
    let now = chrono::Utc::now().timestamp_millis();
    fake.add(Fake::thread(id, &["INBOX"], now));
    fake.changes.lock().unwrap().threads = vec![id.to_string()];
}

/// Loads pages until at least `count` conversations are listed.
fn list_down_to(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, count: usize) {
    for _ in 0..200 {
        if rows(maille, cx).len() >= count {
            return;
        }
        maille.update(cx, |maille, cx| maille.load_more(cx));
        cx.run_until_parked();
    }
    panic!("only {} listed", rows(maille, cx).len());
}

fn check(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) {
    maille.update(cx, |maille, cx| maille.refresh(cx));
    cx.run_until_parked();
}

/// Steps down a long list until it moves: how far it moved, its height and a row's, and how
/// many more steps leave it still.
fn stepped_past_the_bottom(landing: crate::list_look::Landing) -> (f32, f32, f32, usize) {
    let fake = inbox_of("me@example.com", "t", 60);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    maille.update(cx, |maille, _| maille.look.landing = landing);
    let step = |cx: &mut gpui::VisualTestContext| {
        maille.update(cx, |maille, cx| maille.step(1, cx));
        cx.run_until_parked();
        maille.read_with(cx, |maille, _| -from_screen(maille.list_scroll.offset().y))
    };
    let moved = (0..40).map(|_| step(cx)).find(|to| *to > 0.);
    let moved = moved.expect("the list moves");
    let still = (0..40).take_while(|_| step(cx) == moved).count();
    maille.read_with(cx, |maille, _| {
        let view = from_screen(maille.list_scroll.bounds().size.height);
        (moved, view, maille.row_height(), still)
    })
}

#[test]
fn stepping_past_the_bottom_lands_where_it_is_set_to() {
    use crate::list_look::Landing;
    // By a row each time.
    let (moved, _, row, still) = stepped_past_the_bottom(Landing::Bottom);
    assert!(moved < row + 20., "{moved}");
    assert_eq!(still, 0);
    // Then the rows of the half below are gone through with the list still.
    let (moved, view, row, half) = stepped_past_the_bottom(Landing::Middle);
    assert!(moved > view / 3. && moved < view * 0.6, "{moved} of {view}");
    assert!(half >= ((view / 2. - row) / (row + 10.)) as usize, "{half}");
    // And nearly all of them from the top.
    let (moved, view, _, whole) = stepped_past_the_bottom(Landing::Top);
    assert!(moved > view * 0.7, "{moved} of {view}");
    assert!(whole > half, "{whole}, not more than {half}");
}

#[test]
fn a_check_keeps_a_long_list_as_far_as_it_was_scrolled() {
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&maille, cx, 600);
    let listed = rows(&maille, cx);
    check(&maille, cx);
    assert_eq!(rows(&maille, cx).len(), listed.len());
    assert_eq!(rows(&maille, cx), listed);
    // The next pages go on from there, with no gap and nothing twice.
    list_down_to(&maille, cx, 900);
    assert_eq!(rows(&maille, cx), named("t", 900));
}

#[test]
fn a_check_takes_out_what_is_gone_however_far_down() {
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&maille, cx, 600);
    let listed = rows(&maille, cx);
    downloaded(&maille, cx);
    fake.threads.lock().unwrap().retain(|t| t.id != "t550");
    fake.changes.lock().unwrap().threads = vec!["t550".to_string()];
    check(&maille, cx);
    let now = rows(&maille, cx);
    assert!(!now.contains(&"t550".to_string()));
    assert!(now.len() >= listed.len() - 1, "{}", now.len());
}

#[test]
fn a_page_that_comes_while_a_check_is_on_its_way_stays() {
    let fake = inbox_of("me@example.com", "t", 400);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&maille, cx, 100);
    let before = rows(&maille, cx).len();
    // The check has read the list as deep as it was; the page is in before its answer.
    maille.update(cx, |maille, cx| {
        maille.refresh(cx);
        assert!(maille.fetching());
        maille.load_more(cx);
        assert!(maille.loading_more);
    });
    cx.run_until_parked();
    let listed = rows(&maille, cx);
    assert!(listed.len() > before, "{} of {before}", listed.len());
    assert_eq!(listed, named("t", listed.len()));
    list_down_to(&maille, cx, 400);
    assert_eq!(rows(&maille, cx), named("t", 400));
}

/// Where conversation `id`'s row is on screen, from the top of the list's view.
fn on_screen(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, id: &str) -> f32 {
    maille.read_with(cx, |maille, _| {
        let slots = maille.list_slots(&maille.visible());
        let k = slots
            .iter()
            .position(|s| {
                matches!(*s, super::list::Slot::Row(i) if maille.mails[i].id.as_deref() == Some(id))
            })
            .expect("listed");
        super::list::slot_top(&slots, k, maille.row_text().height())
            + from_screen(maille.list_scroll.offset().y)
    })
}

#[test]
fn new_mail_above_moves_nothing_on_screen_unless_at_the_top() {
    let fake = inbox_of("me@example.com", "t", 300);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&maille, cx, 200);
    let scroll = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |maille, _| from_screen(maille.list_scroll.offset().y))
    };
    // At the top, it shows there.
    assert!(maille.read_with(cx, |maille, _| maille.list_laid_out()));
    arrives(&maille, cx, &fake, "n1");
    check(&maille, cx);
    assert_eq!(rows(&maille, cx)[0], "n1");
    assert_eq!(scroll(&maille, cx), 0.);
    // Further down, the rows on screen stay where they are.
    maille.update(cx, |maille, cx| {
        let row_h = maille.row_text().height();
        let to = gpui::point(px(0.), to_screen(-60. * row_h));
        maille.list_scroll.set_offset(to);
        cx.notify();
    });
    cx.run_until_parked();
    let before = on_screen(&maille, cx, "t62");
    arrives(&maille, cx, &fake, "n2");
    check(&maille, cx);
    assert_eq!(rows(&maille, cx)[0], "n2");
    let after = on_screen(&maille, cx, "t62");
    assert!((after - before).abs() < 1., "from {before} to {after}");
    // Nor without the kept mail, where the change feed is put into the list itself.
    maille.update(cx, |maille, _| {
        maille.dbs.clear();
        let record = maille.record_for(maille.mailbox);
        maille.synced_to.insert(record, "1".into());
        maille.paged.insert(maille.mailbox);
    });
    arrives(&maille, cx, &fake, "n3");
    check(&maille, cx);
    assert_eq!(rows(&maille, cx)[0], "n3");
    let after = on_screen(&maille, cx, "t62");
    assert!((after - before).abs() < 1., "from {before} to {after}");
}

#[test]
fn a_check_keeps_all_inboxes_as_far_as_they_were_scrolled() {
    let work = inbox_of("me@work.example", "w", 800);
    let home = inbox_of("me@home.example", "h", 800);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    assert_eq!(maille.read_with(cx, |n, _| n.mailbox), View::ALL_INBOXES);
    list_down_to(&maille, cx, 1200);
    let of = |listed: &[String], name: &str| {
        listed
            .iter()
            .filter(|id| id.starts_with(name))
            .cloned()
            .collect::<Vec<_>>()
    };
    let listed = rows(&maille, cx);
    check(&maille, cx);
    let now = rows(&maille, cx);
    assert!(
        now.len() >= listed.len(),
        "{} of {}",
        now.len(),
        listed.len()
    );
    list_down_to(&maille, cx, 1600);
    let all = rows(&maille, cx);
    assert_eq!(of(&all, "w"), named("w", 800));
    assert_eq!(of(&all, "h"), named("h", 800));
}

#[test]
fn offline_an_account_that_opens_late_brings_its_kept_mail_to_all_inboxes() {
    let servers = [
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) =
        launched_after(&mut app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert!(rows(&maille, cx).contains(&"h0".to_string()));
    maille.update(cx, |maille, cx| maille.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    // The second's connection and store let go, as at launch before its sign-in is found.
    maille.update(cx, |maille, cx| {
        maille.others.remove(&ids[1]);
        maille.other_stores.remove(&ids[1]);
        maille.forget_db(&ids[1]);
        maille.forget_every();
        maille.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    let listed = rows(&maille, cx);
    assert!(listed.contains(&"w0".to_string()));
    assert!(!listed.contains(&"h0".to_string()));
    for fake in &servers {
        fake.offline
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    // A click asked for a conversation that no kept mail has.
    let wanted = mailbox::Wanted {
        account: ids[1].clone(),
        id: "new".into(),
        listings: 1,
    };
    maille.update(cx, |maille, cx| {
        maille.open_when_listed = Some(wanted.clone());
        maille.connect_others(cx);
    });
    cx.run_until_parked();
    let listed = rows(&maille, cx);
    assert!(listed.contains(&"w0".to_string()));
    assert!(listed.contains(&"h0".to_string()));
    // No server has listed anything: it is still asked for.
    let still = maille.read_with(cx, |maille, _| maille.open_when_listed.clone());
    assert_eq!(still, Some(wanted));
}

#[test]
fn a_click_that_opens_maille_opens_mail_that_came_while_it_was_closed() {
    let servers = [
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
        inbox_of("me@club.example", "c", 3),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, closed, cx) = launched_with(&mut app, &servers);
    // No kept mail has it, only the checks of its account.
    arrives(&closed, cx, &servers[2], "new");
    let (maille, cx) = app.add_window_view(|_, cx| {
        let mut maille = Maille::new(cx);
        maille.open_thread(format!("acct:{}:new", ids[2]), cx);
        maille
    });
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    maille.read_with(cx, |maille, _| {
        assert!(maille.opened.is_some());
        assert_eq!(maille.mails[maille.selected].id.as_deref(), Some("new"));
    });
}

#[test]
fn a_check_started_before_an_account_connected_leaves_its_mail() {
    let servers = [
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) =
        launched_after(&mut app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert!(rows(&maille, cx).contains(&"h0".to_string()));
    // The check asks the first account alone: the second connects right after it starts.
    maille.update(cx, |maille, cx| {
        let second = maille.others.remove(&ids[1]).expect("connected");
        maille.refresh(cx);
        assert!(maille.fetching());
        maille.others.insert(ids[1].clone(), second);
    });
    // At every step: gone for a moment would be a flicker.
    while cx.executor().tick() {
        assert!(rows(&maille, cx).contains(&"h0".to_string()));
    }
    assert!(!maille.read_with(cx, |maille, _| maille.fetching()));
}

#[test]
fn the_row_lit_for_space_comes_into_view_once_as_it_lights() {
    let fake = inbox_of("me@example.com", "t", 300);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&maille, cx, 200);
    assert!(maille.read_with(cx, |maille, _| maille.list_laid_out()));
    let view_h = maille.read_with(cx, |maille, _| maille.list_scroll.bounds().size.height);
    let view_h = from_screen(view_h);
    let unread_only = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, id: &str| {
        maille.update(cx, |maille, cx| {
            for m in &mut maille.mails {
                m.unread = m.id.as_deref() == Some(id);
            }
            cx.notify();
        });
        cx.run_until_parked();
    };
    // Far below the window, nothing open, the switch off: the list stays at the top.
    unread_only(&maille, cx, "t150");
    assert!(on_screen(&maille, cx, "t150") > view_h);
    // On, the row lights, and the list goes down to it.
    maille.update(cx, |maille, cx| {
        maille.settings.space_next_unread = true;
        cx.notify();
    });
    cx.run_until_parked();
    let lit = maille.read_with(cx, |maille, _| {
        let i = maille.space_start().expect("lit");
        maille.mails[i].id.clone()
    });
    assert_eq!(lit.as_deref(), Some("t150"));
    let top = on_screen(&maille, cx, "t150");
    assert!((0.0..=view_h).contains(&top), "{top} of {view_h}");
    // Only as it lights: scrolled back up, and the lit row moving on, the list stays put.
    maille.update(cx, |maille, cx| {
        maille.list_scroll.set_offset(gpui::point(px(0.), px(0.)));
        cx.notify();
    });
    cx.run_until_parked();
    unread_only(&maille, cx, "t180");
    assert!(on_screen(&maille, cx, "t180") > view_h);
}

/// Unread picked while the count says there are some and none is listed yet.
fn seeking(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) -> bool {
    maille.read_with(cx, |maille, _| maille.seeking_unread())
}

#[test]
fn unread_mail_further_down_is_loaded_when_unread_is_picked() {
    let fake = inbox_of("me@example.com", "t", 400);
    for thread in fake.threads.lock().unwrap().iter_mut() {
        if thread.id == "t300" {
            // Unread in its message's labels too, which its listed row goes by.
            *thread = Fake::thread("t300", &["INBOX", "UNREAD"], thread.timestamp_ms);
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    maille.update(cx, |maille, cx| {
        assert!(maille.mails.len() < 300, "{} listed", maille.mails.len());
        assert_eq!(maille.unread_shown(), 1);
        maille.set_unread_only(true, cx);
        // The list stays, with its filters and rows on their way.
        assert!(maille.seeking_unread());
        assert!(!maille.list_slots(&maille.visible()).is_empty());
    });
    cx.run_until_parked();
    for _ in 0..40 {
        if !seeking(&maille, cx) {
            break;
        }
        maille.update(cx, |maille, cx| maille.load_more(cx));
        cx.run_until_parked();
    }
    assert!(maille.read_with(cx, |maille, _| maille.unread_only));
    let listed = maille.read_with(cx, |maille, _| {
        let ids = maille.visible().into_iter();
        ids.map(|i| maille.mails[i].id.clone().unwrap_or_default())
            .collect::<Vec<_>>()
    });
    assert_eq!(listed, ["t300"]);
}

#[test]
fn looking_for_unread_mail_ends_back_in_all() {
    let fake = inbox_of("me@example.com", "t", 200);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let pick = |cx: &mut gpui::VisualTestContext| {
        maille.update(cx, |maille, cx| {
            // A count that is behind: nothing is unread.
            maille.counts.insert("INBOX".into(), (3, 200));
            maille.set_unread_only(true, cx);
            assert!(maille.seeking_unread());
        });
    };
    let in_all = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        assert!(!maille.read_with(cx, |maille, _| maille.unread_only));
    };
    // A page that does not load: not asked for again and again behind a loading screen.
    pick(cx);
    maille.update(cx, |maille, cx| {
        maille.more_failed.insert(maille.mailbox);
        assert!(!maille.seeking_unread() && !maille.holding_unlisted());
        cx.notify();
    });
    in_all(cx);
    // No more pages.
    maille.update(cx, |maille, _| maille.more_failed.clear());
    pick(cx);
    for _ in 0..40 {
        if !seeking(&maille, cx) {
            break;
        }
        maille.update(cx, |maille, cx| maille.load_more(cx));
        cx.run_until_parked();
    }
    in_all(cx);
}

/// Under Unread, the unread conversations of `opened` opened one after the other, the split
/// view closed on the last one or not: what is listed there then, and once Unread is picked
/// again.
fn read_under_unread(keep_read: bool, opened: &[&str], leave: bool) -> (Vec<String>, Vec<String>) {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for (n, id) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        let labels: &[&str] = match id {
            "d" => &["INBOX"],
            _ => &["INBOX", "UNREAD"],
        };
        fake.add(Fake::thread(id, labels, now - (n as i64 + 1) * 60_000));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let listed = |cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |maille, _| {
            let rows = maille.visible().into_iter();
            rows.map(|i| maille.mails[i].id.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        })
    };
    maille.update(cx, |maille, cx| {
        maille.look.keep_read = keep_read;
        maille.set_unread_only(true, cx);
    });
    cx.run_until_parked();
    for id in opened {
        maille.update(cx, |maille, cx| {
            let row = maille
                .mails
                .iter()
                .position(|m| m.id.as_deref() == Some(*id));
            let row = row.expect("listed");
            maille.click_row(row, Default::default(), 1, cx);
            maille.set_unread(row, false, cx);
        });
        cx.run_until_parked();
    }
    if leave {
        maille.update(cx, |maille, cx| {
            maille.reader_idle = true;
            cx.notify();
        });
        cx.run_until_parked();
    }
    let read = listed(cx);
    maille.update(cx, |maille, cx| {
        maille.set_unread_only(false, cx);
        maille.set_unread_only(true, cx);
    });
    cx.run_until_parked();
    (read, listed(cx))
}

#[test]
fn mail_read_under_unread_stays_there_until_it_is_come_back_to() {
    let (read, back) = read_under_unread(true, &["a", "b", "c"], false);
    assert_eq!(read, ["a", "b", "c", "e"], "never d, read before");
    assert_eq!(back, ["e"]);
}

#[test]
fn all_read_under_unread_and_the_last_one_closed_they_are_still_listed() {
    let (read, back) = read_under_unread(true, &["a", "b", "c", "e"], true);
    assert_eq!(read, ["a", "b", "c", "e"]);
    // Nothing is unread to come back to: Unread stays, with nothing listed.
    assert!(back.is_empty(), "{back:?}");
}

#[test]
fn mail_read_under_unread_goes_with_the_switch_off() {
    let (read, _) = read_under_unread(false, &["a", "b", "c"], false);
    assert_eq!(read, ["c", "e"], "the open one, and the one unread");
}

#[test]
fn mail_read_under_unread_is_gone_once_another_account_was_shown() {
    let now = chrono::Utc::now().timestamp_millis();
    let account = |address: &str, first: &str| {
        let fake = Fake::new(address);
        for n in 1..=4 {
            fake.add(Fake::thread(
                &format!("{first}{n}"),
                &["INBOX", "UNREAD"],
                now - n * 60_000,
            ));
        }
        fake
    };
    let mut app = gpui::TestAppContext::single();
    let accounts = [
        account("work@example.com", "w"),
        account("home@example.com", "h"),
    ];
    let (_one, ids, maille, cx) = launched_with(&mut app, &accounts);
    maille.update(cx, |maille, cx| {
        maille.look.keep_read = true;
        maille.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let show = |at: usize, cx: &mut gpui::VisualTestContext| {
        maille.update(cx, |maille, cx| maille.switch_account(ids[at].clone(), cx));
        cx.run_until_parked();
    };
    show(0, cx);
    let listed = |cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |maille, _| {
            let rows = maille.visible().into_iter();
            rows.map(|i| maille.mails[i].id.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        })
    };
    maille.update(cx, |maille, cx| maille.set_unread_only(true, cx));
    cx.run_until_parked();
    for row in 0..3 {
        maille.update(cx, |maille, cx| {
            maille.click_row(row, Default::default(), 1, cx);
            maille.set_unread(row, false, cx);
        });
        cx.run_until_parked();
    }
    assert_eq!(listed(cx), ["w1", "w2", "w3", "w4"]);
    show(1, cx);
    show(0, cx);
    assert_eq!(listed(cx), ["w4"], "not even the last one opened");
    // The keys go on from what is listed.
    maille.update(cx, |maille, cx| maille.step(1, cx));
    cx.run_until_parked();
    maille.read_with(cx, |maille, _| {
        assert_eq!(maille.mails[maille.selected].id.as_deref(), Some("w4"));
        assert!(!maille.reader_idle, "it opens");
    });
}

/// Under Unread with the switch on, the newest conversation opened last, then `away` and back
/// to the Inbox: what is listed there.
fn back_under_unread(away: fn(&mut Maille, &mut Context<Maille>)) -> Vec<String> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for (n, id) in ["a", "b", "c"].into_iter().enumerate() {
        fake.add(Fake::thread(
            id,
            &["INBOX", "UNREAD"],
            now - (n as i64 + 1) * 60_000,
        ));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    maille.update(cx, |maille, cx| {
        maille.look.keep_read = true;
        maille.set_unread_only(true, cx);
    });
    cx.run_until_parked();
    for row in [1, 0] {
        maille.update(cx, |maille, cx| {
            maille.click_row(row, Default::default(), 1, cx);
            maille.set_unread(row, false, cx);
        });
        cx.run_until_parked();
    }
    let listed = |cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |maille, _| {
            let rows = maille.visible().into_iter();
            rows.map(|i| maille.mails[i].id.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(listed(cx), ["a", "b", "c"], "read here, and still listed");
    maille.update(cx, away);
    cx.run_until_parked();
    maille.update(cx, |maille, cx| maille.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    listed(cx)
}

#[test]
fn mail_read_under_unread_is_gone_once_another_mailbox_was_shown() {
    let back = back_under_unread(|maille, cx| maille.select_mailbox(View::Starred, cx));
    assert_eq!(back, ["c"]);
}

#[test]
fn mail_read_under_unread_is_gone_once_its_mailbox_is_picked_again() {
    assert_eq!(back_under_unread(|_, _| {}), ["c"]);
}

#[test]
fn maille_warms_the_inbox_without_a_scroll_event() {
    let fake = inbox_of("me@example.com", "t", 137);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    downloaded(&maille, cx);
    for _ in 0..12 {
        cx.executor().advance_clock(Duration::from_millis(50));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        if rows(&maille, cx).len() == 137 {
            break;
        }
    }
    assert_eq!(rows(&maille, cx), named("t", 137));
    assert_eq!(
        maille.read_with(cx, |n, _| from_screen(n.list_scroll.offset().y)),
        0.
    );
}
