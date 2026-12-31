//! Switching between accounts that are already connected: the account comes back as it
//! was left (its list, mailbox, selection and counts), at once, on the connection and store
//! already open for it, and what was on its way for the account left never lands in the
//! one shown (in GPUI's test app, with servers in memory, as `app_tests`).

use super::app_tests::{launched_with, rows, sent, undo_time, wait};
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

/// Two accounts launched, the first shown, and the second connected in the background with
/// its store open, as they are a few seconds after launch.
fn two_connected(
    app: &mut gpui::TestAppContext,
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<Maille>,
    &mut gpui::VisualTestContext,
) {
    let (work, home) = (
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    );
    connected(app, &[work, home])
}

/// The same with these servers.
fn connected<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<Maille>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, ids, maille, cx) = launched_with(app, servers);
    for _ in 0..50 {
        let ready = maille.read_with(cx, |maille, _| {
            maille.others.contains_key(&ids[1]) && maille.other_stores.contains_key(&ids[1])
        });
        if ready {
            return (one, ids, maille, cx);
        }
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    panic!("the second account never connected in the background");
}

fn shown(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) -> String {
    maille.read_with(cx, |maille, _| maille.account_id.clone())
}

/// Switches to `id`, and how long until its list was there to draw, running the app's work
/// a task at a time (wall clock: the store's and the keychain's work is real here). Whether
/// it was there as the switch returned, before any task ran.
fn timed_switch(
    maille: &Entity<Maille>,
    cx: &mut gpui::VisualTestContext,
    id: &str,
) -> (Duration, bool) {
    let listed = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |maille, _| {
            maille.status == Status::Ready && !maille.visible().is_empty()
        })
    };
    let began = std::time::Instant::now();
    maille.update(cx, |maille, cx| maille.switch_account(id.to_string(), cx));
    let at_once = listed(maille, cx);
    for _ in 0..10_000 {
        if listed(maille, cx) {
            break;
        }
        if !cx.executor().tick() {
            cx.executor().advance_clock(Duration::from_millis(10));
        }
    }
    (began.elapsed(), at_once)
}

#[test]
fn switching_to_a_connected_account_shows_its_list_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_connected(&mut app);
    let mut times = Vec::new();
    // To the other account and back, a few times: each switch is to one shown before.
    for round in 0..6 {
        let to = &ids[(round + 1) % 2];
        let (took, at_once) = timed_switch(&maille, cx, to);
        assert_eq!(&shown(&maille, cx), to);
        cx.run_until_parked();
        times.push((took, at_once));
    }
    for (took, at_once) in &times {
        eprintln!(
            "account switch: list there in {:.2} ms{}",
            took.as_secs_f64() * 1000.0,
            if *at_once {
                " (as the switch returned)"
            } else {
                ""
            }
        );
    }
    // Every switch after the first to each account is to one already shown.
    assert!(
        times.iter().skip(2).all(|(_, at_once)| *at_once),
        "{times:?}"
    );
}

#[test]
fn back_to_an_account_its_view_and_counts_are_as_they_were_left() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_connected(&mut app);
    // Work's list, a thread a few rows down picked, scrolled down a little.
    let scrolled = gpui::point(px(0.), px(-120.));
    maille.update(cx, |maille, cx| {
        maille.selected = 4;
        maille.list_scroll.set_offset(scrolled);
        cx.notify();
    });
    cx.run_until_parked();
    let left = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |maille, _| {
            (
                maille.mailbox,
                maille.selected,
                maille.counts.get("INBOX").copied(),
                maille.account.clone(),
            )
        })
    };
    let work_view = left(&maille, cx);
    let work_rows = rows(&maille, cx);
    assert!(work_rows.len() > 4);
    // To home: its own list, nothing of work's.
    maille.update(cx, |maille, cx| maille.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    let home_rows = rows(&maille, cx);
    assert!(
        home_rows.iter().all(|id| id.starts_with('h')),
        "{home_rows:?}"
    );
    maille.update(cx, |maille, cx| {
        maille.selected = 2;
        cx.notify();
    });
    // Back to work: as it was left, as the switch returns.
    maille.update(cx, |maille, cx| maille.switch_account(ids[0].clone(), cx));
    assert_eq!(rows(&maille, cx), work_rows);
    assert_eq!(left(&maille, cx), work_view);
    cx.run_until_parked();
    assert_eq!(rows(&maille, cx), work_rows);
    assert_eq!(left(&maille, cx).1, 4, "the thread picked stays picked");
    let offset = maille.read_with(cx, |maille, _| maille.list_scroll.offset());
    assert_eq!(offset, scrolled, "scrolled as far as it was");
    // And home as it was left too.
    maille.update(cx, |maille, cx| maille.switch_account(ids[1].clone(), cx));
    assert_eq!(rows(&maille, cx), home_rows);
    assert_eq!(maille.read_with(cx, |n, _| n.selected), 2);
}

#[test]
fn an_account_left_under_all_inboxes_opens_on_its_inbox_from_its_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_connected(&mut app);
    let row = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, id: &str| {
        let row = SidebarRow::Account(id.to_string());
        maille.update(cx, |maille, cx| maille.go_to_row(row, cx));
    };
    maille.update(cx, |maille, cx| {
        maille.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    row(&maille, cx, &ids[1]);
    cx.run_until_parked();
    // One click, and its own Inbox is there: not every account's.
    row(&maille, cx, &ids[0]);
    assert_eq!(shown(&maille, cx), ids[0]);
    assert_eq!(maille.read_with(cx, |n, _| n.mailbox), View::Inbox);
    cx.run_until_parked();
    let listed = rows(&maille, cx);
    assert!(!listed.is_empty());
    assert!(listed.iter().all(|id| id.starts_with('w')), "{listed:?}");
    // Left on a mailbox of its own, it still comes back there.
    maille.update(cx, |maille, cx| maille.select_mailbox(View::Sent, cx));
    cx.run_until_parked();
    row(&maille, cx, &ids[1]);
    cx.run_until_parked();
    row(&maille, cx, &ids[0]);
    assert_eq!(maille.read_with(cx, |n, _| n.mailbox), View::Sent);
}

#[test]
fn a_conversation_done_before_a_switch_never_comes_back_in_the_other_accounts_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_connected(&mut app);
    let show = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, view: View| {
        maille.update(cx, |maille, cx| maille.select_mailbox(view, cx));
        cx.run_until_parked();
    };
    // Marks work's conversation `id` done, or not done any more, where it is listed.
    let done = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, id: &str| {
        maille.update(cx, |maille, cx| {
            let listed = |mail: &Mail| mail.id.as_deref() == Some(id);
            maille.selected = maille.mails.iter().position(listed).expect("listed");
            maille.mark_done(cx);
        });
        cx.run_until_parked();
    };
    show(&maille, cx, View::Inbox);
    let id = rows(&maille, cx)[0].clone();
    show(&maille, cx, View::ALL_INBOXES);
    done(&maille, cx, &id);
    // Back in the inbox while the other account is shown, its own Inbox kept.
    maille.update(cx, |maille, cx| maille.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    let home = rows(&maille, cx);
    show(&maille, cx, View::every(View::Done));
    done(&maille, cx, &id);
    maille.update(cx, |maille, cx| maille.select_mailbox(View::Inbox, cx));
    assert_eq!(rows(&maille, cx), home);
    // Every account's Inbox has it again at once.
    maille.update(cx, |maille, cx| {
        maille.select_mailbox(View::ALL_INBOXES, cx)
    });
    assert!(rows(&maille, cx).contains(&id));
}

#[test]
fn what_was_on_its_way_for_the_account_left_does_not_land_in_the_one_shown() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_connected(&mut app);
    // A check of work's inbox on its way as the switch happens.
    maille.update(cx, |maille, cx| {
        maille.refresh(cx);
        maille.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&maille, cx);
    assert!(!listed.is_empty());
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    // And one of work's, started before switching away and back, does not either: home's
    // check is the one that lands.
    maille.update(cx, |maille, cx| {
        maille.refresh(cx);
        maille.switch_account(ids[0].clone(), cx);
        maille.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&maille, cx);
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    assert_eq!(shown(&maille, cx), ids[1]);
}

#[test]
fn the_account_left_goes_back_to_the_background_checks_and_the_one_shown_leaves_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_connected(&mut app);
    let (work_store, home_store, home_db) = maille.read_with(cx, |maille, _| {
        (
            maille.store.clone().expect("work's store is open"),
            maille
                .other_stores
                .get(&ids[1])
                .cloned()
                .expect("home's store is open"),
            maille.db_of(&ids[1]).expect("home's mail is kept"),
        )
    });
    maille.update(cx, |maille, cx| maille.switch_account(ids[1].clone(), cx));
    // Connected as the switch returns: nothing is read from the keychain.
    maille.read_with(cx, |maille, _| {
        assert!(maille.connection.is_some());
        assert!(!maille.keychain.any());
    });
    cx.run_until_parked();
    maille.read_with(cx, |maille, _| {
        // The same stores, handed over, not opened again.
        let shown = maille.store.clone().expect("home's store is shown");
        assert!(Arc::ptr_eq(&shown, &home_store), "home's store is reused");
        let db = maille.db_of(&ids[1]).expect("home's mail is kept");
        assert!(Arc::ptr_eq(&db, &home_db), "home's mail database is reused");
        let away = maille
            .other_stores
            .get(&ids[0])
            .expect("work's store stays open");
        assert!(Arc::ptr_eq(away, &work_store));
        // Work is checked in the background now, and home no longer is.
        assert!(maille.others.contains_key(&ids[0]));
        assert!(!maille.others.contains_key(&ids[1]));
        assert!(!maille.other_stores.contains_key(&ids[1]));
    });
}

#[test]
fn back_to_an_account_whose_picked_thread_was_cleared_the_next_one_is_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_connected(&mut app);
    // Work's third and fifth rows cleared (archived, on their way out), the fifth picked.
    let next = maille.update(cx, |maille, cx| {
        maille.done[2] = true;
        maille.done[4] = true;
        maille.selected = 4;
        cx.notify();
        maille.mails[5].id.clone().expect("a thread")
    });
    maille.update(cx, |maille, cx| maille.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    maille.update(cx, |maille, cx| maille.switch_account(ids[0].clone(), cx));
    // Back on work, the thread under it is picked, as after clearing it.
    let picked = maille.read_with(cx, |maille, _| maille.mails[maille.selected].id.clone());
    assert_eq!(picked, Some(next));
}

/// The window a message being written has to itself.
fn own_window(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) -> gpui::AnyWindowHandle {
    maille
        .read_with(cx, |maille, _| {
            maille.compose_host.filter(|_| maille.compose_detached)
        })
        .expect("a message in a window of its own")
}

/// Sends what is written in `own`, past its undo time.
fn send_from(
    maille: &Entity<Maille>,
    cx: &mut gpui::VisualTestContext,
    own: gpui::AnyWindowHandle,
) {
    maille.update(cx, |maille, cx| {
        maille.on_desk(Some(own), cx, |maille, cx| maille.send_mail(cx));
    });
    let undo = undo_time(maille, cx);
    wait(cx, undo + Duration::from_secs(2));
}

#[test]
fn a_reply_in_its_own_window_stays_with_its_account() {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
    );
    let (_one, ids, maille, cx) = connected(&mut app, &[work.clone(), home.clone()]);
    maille.update(cx, |maille, cx| {
        maille.settings.compose_in_window = true;
        assert!(maille.open_listed(&ids[0], "w0", cx));
    });
    wait(cx, Duration::from_secs(1));
    maille.update(cx, |maille, cx| maille.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let own = own_window(&maille, cx);
    cx.cx.simulate_input(own, "The figures you asked for");
    wait(cx, Duration::from_secs(4));

    // The other account is picked in the main window, and the reply finished in its own.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    maille.update(cx, |maille, cx| {
        maille.go_to_row(SidebarRow::Account(ids[1].clone()), cx)
    });
    cx.run_until_parked();
    assert_eq!(shown(&maille, cx), ids[1]);
    cx.cx
        .update_window(own, |_, window, _| window.activate_window())
        .expect("its window is open");
    cx.cx.simulate_input(own, " follow on Monday");
    wait(cx, Duration::from_secs(6));
    assert!(
        home.drafts.lock().unwrap().is_empty(),
        "a copy in home's Drafts"
    );
    send_from(&maille, cx, own);
    assert_eq!(sent(&home), []);
    assert_eq!(sent(&work).len(), 1);
}

#[test]
fn a_new_message_in_its_own_window_stays_with_its_account_when_the_space_changes() {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
    );
    let (_one, ids, maille, cx) = connected(&mut app, &[work.clone(), home.clone()]);
    let other = maille.update(cx, |maille, cx| {
        let other = maille.settings.add_space("Work", "Home", None, None);
        maille.settings.set_account_space(&ids[1], &other);
        maille.settings.compose_in_window = true;
        maille.open_compose(ComposeKind::New, cx);
        other
    });
    cx.run_until_parked();
    let own = own_window(&maille, cx);
    maille.update(cx, |maille, cx| {
        maille.on_desk(Some(own), cx, |maille, cx| {
            let composer = maille.compose.as_mut().expect("its composer");
            composer.chips[0].push("client@example.com".into());
            composer
                .subject
                .clone()
                .update(cx, |input, cx| input.set("Contract".into(), usize::MAX, cx));
        })
    });
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    maille.update(cx, |maille, cx| maille.switch_space(&other, cx));
    cx.run_until_parked();
    assert_eq!(shown(&maille, cx), ids[1]);
    send_from(&maille, cx, own);
    assert_eq!(sent(&home), []);
    assert_eq!(sent(&work).len(), 1);
}

/// All inboxes with home not answering, reached by `go`: whether home's kept mail is in it.
#[cfg(test)]
fn home_kept_in_all_inboxes(
    go: impl FnOnce(&Entity<Maille>, &mut gpui::VisualTestContext, &[String]),
) -> (bool, Vec<String>) {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 7),
        inbox_of("me@home.example", "h", 18),
    );
    let (_one, ids, maille, cx) = connected(&mut app, &[work, home.clone()]);
    maille.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    wait(cx, Duration::from_secs(5));
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    go(&maille, cx, &ids);
    cx.run_until_parked();
    let rows = rows(&maille, cx);
    (rows.iter().any(|id| id.starts_with('h')), rows)
}

#[test]
fn an_account_that_cannot_be_checked_keeps_its_mail_in_all_inboxes() {
    let kept = [
        home_kept_in_all_inboxes(|n, cx, _| {
            n.update(cx, |n, cx| n.refresh(cx));
        }),
        home_kept_in_all_inboxes(|n, cx, ids| {
            n.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
            cx.run_until_parked();
            n.update(cx, |n, cx| n.switch_account(ids[0].clone(), cx));
            cx.run_until_parked();
            n.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
        }),
        // Its rows not on screen as the check answers (a list let go of).
        home_kept_in_all_inboxes(|n, cx, _| {
            n.update(cx, |n, cx| {
                n.mails
                    .retain(|m| m.id.as_deref().is_some_and(|id| id.starts_with('w')));
                n.done = vec![false; n.mails.len()];
                n.refresh(cx);
            });
        }),
    ];
    assert!(kept.iter().all(|(home, _)| *home), "{kept:?}");
}
