//! A mailbox lists its conversations without their messages (`Row::loaded`): what the app
//! reads of one, and when, comes from the mail kept on this Mac, never from the server again
//! (in GPUI's test app, with a server in memory, as `app_tests`).

use super::app_tests::{OneApp, launched_with};
use super::*;
use gpui::Modifiers;
use maille_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

const THREADS: usize = 12;
/// A row no one has looked at, nor any beside it.
const FAR: usize = 8;

type Launched<'a> = (
    OneApp,
    Arc<Fake>,
    Entity<Maille>,
    &'a mut gpui::VisualTestContext,
);

/// The app on an Inbox of `THREADS` conversations, `t0` the newest, every one of them kept
/// on this Mac with its messages, as `made` leaves them.
fn kept_inbox(app: &mut gpui::TestAppContext, made: impl Fn(&mut mail::Summary)) -> Launched<'_> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..THREADS {
        let at = now - (i as i64 + 1) * 60_000;
        let mut thread = Fake::thread(&format!("t{i}"), &["INBOX"], at);
        made(&mut thread);
        fake.add(thread);
    }
    let (one, _, maille, cx) = launched_with(app, std::slice::from_ref(&fake));
    settle(cx);
    maille.read_with(cx, |maille, _| {
        assert_eq!(maille.mails.len(), THREADS);
        let db = maille.db_of(&maille.account_id).expect("the kept mail");
        for (i, row) in maille.mails.iter().enumerate() {
            let id = format!("t{i}");
            let mut messages = mail::Provider::thread(&*fake, &id).expect("its messages");
            messages[0].draft = crate::data::has_draft(row);
            assert!(db.keep_thread(&id, messages).expect("kept"));
        }
    });
    list_again(&maille, cx);
    (one, fake, maille, cx)
}

/// The Inbox as it is first listed: nothing of it read.
fn list_again(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) {
    maille.update(cx, |maille, cx| {
        maille.select_mailbox(View::Trash, cx);
        maille.cache.clear();
    });
    settle(cx);
    maille.update(cx, |maille, cx| maille.select_mailbox(View::Inbox, cx));
    settle(cx);
    maille.read_with(cx, |maille, _| assert_eq!(maille.mails.len(), THREADS));
}

fn settle(cx: &mut gpui::VisualTestContext) {
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
    }
}

fn click(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, row: usize) {
    maille.update(cx, |maille, cx| {
        maille.click_row(row, Modifiers::default(), 1, cx)
    });
}

fn loaded_rows(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) -> Vec<usize> {
    maille.read_with(cx, |maille, _| {
        (0..maille.mails.len())
            .filter(|row| maille.mails[*row].loaded)
            .collect()
    })
}

/// What the message being written quotes or forwards.
fn quoted(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) -> Option<String> {
    maille.read_with(cx, |maille, _| {
        let composer = maille.compose.as_ref()?;
        Some(composer.quoted.clone().unwrap_or_default())
    })
}

#[test]
fn the_top_rows_are_read_ahead_from_this_mac_not_downloaded_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, maille, cx) = kept_inbox(&mut app, |_| {});
    let asked = fake.downloaded.load(SeqCst);
    list_again(&maille, cx);
    maille.update(cx, |maille, cx| maille.reload(cx));
    settle(cx);
    assert_eq!(loaded_rows(&maille, cx), [1, 2]);
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_row_opens_from_this_mac_offline_too_with_the_ones_beside_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, maille, cx) = kept_inbox(&mut app, |_| {});
    let asked = fake.downloaded.load(SeqCst);
    fake.offline.store(true, SeqCst);
    click(&maille, cx, FAR);
    settle(cx);
    let read = loaded_rows(&maille, cx);
    assert!(
        read.ends_with(&[FAR - 1, FAR, FAR + 1]) && !read.contains(&(FAR - 2)),
        "{read:?}"
    );
    maille.read_with(cx, |maille, _| {
        assert_eq!(maille.selected, FAR);
        let mail = &maille.mails[FAR];
        assert!(!mail.body.is_empty() && !mail.header.key.is_empty());
        assert!(maille.body_failed.is_empty());
    });
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_conversation_with_a_draft_shows_from_this_mac_while_the_server_is_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, maille, cx) = kept_inbox(&mut app, |thread| {
        thread.message_labels[0].push("DRAFT".into());
    });
    let asked = fake.downloaded.load(SeqCst);
    fake.offline.store(true, SeqCst);
    click(&maille, cx, FAR);
    settle(cx);
    assert!(loaded_rows(&maille, cx).contains(&FAR));
    fake.offline.store(false, SeqCst);
    click(&maille, cx, FAR - 3);
    settle(cx);
    assert!(loaded_rows(&maille, cx).contains(&(FAR - 3)));
    assert!(
        fake.downloaded.load(SeqCst) > asked,
        "it may have been saved elsewhere"
    );
}

#[test]
fn a_draft_saved_since_is_not_shown_as_it_was_kept() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, maille, cx) = kept_inbox(&mut app, |thread| {
        thread.message_labels[0].push("DRAFT".into());
    });
    fake.offline.store(true, SeqCst);
    maille.update(cx, |maille, _| maille.mails[FAR].timestamp_ms += 1_000);
    click(&maille, cx, FAR);
    settle(cx);
    assert!(!loaded_rows(&maille, cx).contains(&FAR));
}

/// Row `FAR` picked with the open one, then no row picked: it is the one the reader shows.
fn picked_then_none(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) {
    click(maille, cx, 0);
    settle(cx);
    maille.update(cx, |maille, cx| {
        maille.click_row(FAR, Modifiers::command(), 1, cx);
        assert_eq!(maille.picked.len(), 2);
        assert!(!maille.mails[FAR].loaded);
        maille.clear_picked(cx);
        assert_eq!(maille.selected, FAR);
    });
}

#[test]
fn the_row_left_when_none_is_picked_any_more_shows_its_message() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = kept_inbox(&mut app, |_| {});
    picked_then_none(&maille, cx);
    settle(cx);
    assert!(loaded_rows(&maille, cx).contains(&FAR));
}

#[test]
fn an_answer_waits_for_the_text_it_quotes() {
    for kind in [
        ComposeKind::Reply,
        ComposeKind::ReplyAll,
        ComposeKind::Forward,
        ComposeKind::ForwardAsAttachment,
    ] {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, maille, cx) = kept_inbox(&mut app, |_| {});
        click(&maille, cx, FAR);
        maille.update(cx, |maille, cx| {
            maille.open_compose(kind, cx);
            assert!(maille.compose.is_none(), "nothing to quote yet");
        });
        settle(cx);
        maille.read_with(cx, |maille, cx| {
            let composer = maille.compose.as_ref().expect("it opened by itself");
            let mail = &maille.mails[FAR];
            assert!(composer.subject.read(cx).text().contains(&mail.subject));
            if kind == ComposeKind::ForwardAsAttachment {
                return;
            }
            let answered = composer.answered.as_ref().expect("what it answers");
            assert_eq!(answered.header.key, mail.header.key);
            assert!(!answered.header.key.is_empty() && !answered.body.is_empty());
            assert!(answered.reply_to.is_some());
        });
    }
}

#[test]
fn a_forward_carries_the_text_that_came() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = kept_inbox(&mut app, |_| {});
    click(&maille, cx, FAR);
    maille.update(cx, |maille, cx| {
        maille.open_compose(ComposeKind::Forward, cx)
    });
    settle(cx);
    let text = maille.read_with(cx, |maille, _| maille.mails[FAR].body[0].text.clone());
    let forwarded = quoted(&maille, cx).expect("the forward opened by itself");
    assert!(forwarded.contains(&text), "{text} in {forwarded}");
}

#[test]
fn an_answer_asked_for_is_dropped_when_another_conversation_is_opened() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = kept_inbox(&mut app, |_| {});
    click(&maille, cx, FAR);
    maille.update(cx, |maille, cx| {
        maille.open_compose(ComposeKind::Reply, cx);
        maille.click_row(1, Modifiers::default(), 1, cx);
        maille.click_row(FAR, Modifiers::default(), 1, cx);
    });
    settle(cx);
    assert_eq!(quoted(&maille, cx), None);
}

#[test]
fn with_no_way_to_the_text_a_reply_opens_and_a_forward_does_not() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, maille, cx) = kept_inbox(&mut app, |_| {});
    let id = format!("t{FAR}");
    maille.read_with(cx, |maille, _| {
        let db = maille.db_of(&maille.account_id).expect("the kept mail");
        // Kept as if it were in Trash, which its row is not: no longer current.
        let mut message = mail::Provider::thread(&*fake, &id).unwrap().remove(0);
        message.bin = Some(mail::Bin::Trash);
        db.keep_thread(&id, vec![message]).expect("kept");
    });
    fake.offline.store(true, SeqCst);
    for (kind, opens) in [(ComposeKind::Forward, false), (ComposeKind::Reply, true)] {
        click(&maille, cx, FAR);
        maille.update(cx, |maille, cx| maille.open_compose(kind, cx));
        settle(cx);
        assert!(!loaded_rows(&maille, cx).contains(&FAR));
        assert_eq!(quoted(&maille, cx).is_some(), opens);
    }
}

#[test]
fn a_row_in_trash_opens_the_message_in_trash() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, maille, cx) = kept_inbox(&mut app, |thread| {
        thread.labels.push("TRASH".into());
        thread.message_count = 2;
        thread.message_labels = vec![vec!["TRASH".into()], vec!["INBOX".into()]];
    });
    maille.read_with(cx, |maille, _| {
        let db = maille.db_of(&maille.account_id).expect("the kept mail");
        for i in 0..THREADS {
            let id = format!("t{i}");
            let message = || mail::Provider::thread(&*fake, &id).unwrap().remove(0);
            let (mut old, mut reply) = (message(), message());
            old.message_id = format!("<old{i}@x>");
            old.timestamp_ms -= 1_000;
            old.bin = Some(mail::Bin::Trash);
            reply.message_id = format!("<reply{i}@x>");
            reply.bin = None;
            assert!(db.keep_thread(&id, vec![old, reply]).unwrap());
        }
    });
    maille.update(cx, |maille, cx| maille.select_mailbox(View::Trash, cx));
    settle(cx);
    let asked = fake.downloaded.load(SeqCst);
    click(&maille, cx, FAR);
    settle(cx);
    maille.read_with(cx, |maille, _| {
        for (row, mail) in maille.mails.iter().enumerate().take(FAR + 2).skip(FAR - 1) {
            assert!(mail.loaded, "row {row}");
            assert_eq!(mail.header.message_id, format!("<old{row}@x>"));
        }
    });
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_window_whose_mailbox_was_left_still_gets_its_message_from_this_mac() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, maille, cx) = kept_inbox(&mut app, |_| {});
    let asked = fake.downloaded.load(SeqCst);
    let id = format!("t{FAR}");
    maille.update(cx, |maille, cx| {
        maille.select_mailbox_now(View::Trash, cx);
        assert!(maille.row_of(&id, &maille.account_id).is_none());
        maille.load_body(id.clone(), maille.account_id.clone(), cx);
    });
    settle(cx);
    maille.read_with(cx, |maille, _| {
        let row = maille.row_or_cached(&id, &maille.account_id);
        assert!(row.is_some_and(|row| row.loaded && !row.body.is_empty()));
    });
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_row_says_who_wrote_last_before_its_messages_are_read() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = kept_inbox(&mut app, |thread| {
        let met = |from: &str, to: &str, sent: bool| mail::Met {
            from: mail::Person {
                name: String::new(),
                address: from.into(),
            },
            to: vec![mail::Person {
                name: String::new(),
                address: to.into(),
            }],
            sent,
            ..Default::default()
        };
        thread.message_count = 2;
        thread.labels.push("SENT".into());
        thread.message_labels = vec![vec!["INBOX".into()], vec!["SENT".into()]];
        thread.sender_address = "me@example.com".into();
        thread.people = vec![
            met("mira@example.org", "me@example.com", false),
            met("me@example.com", "mira@example.org", true),
        ];
    });
    maille.read_with(cx, |maille, _| {
        let row = &maille.mails[FAR];
        assert!(!row.loaded && row.header.from.address.is_empty());
        assert!(crate::data::own_copy(row));
        assert!(maille.sent_last(FAR), "a reminder waits for an answer");
        let own = ["me@example.com".to_string()];
        assert_eq!(
            super::finder::related_person(row, &own),
            Some("mira@example.org")
        );
    });
}

#[test]
fn a_sender_is_blocked_from_the_list_and_unblocked_by_undo() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = kept_inbox(&mut app, |thread| {
        let from = mail::Person {
            name: String::new(),
            address: thread.sender_address.clone(),
        };
        thread.people = vec![mail::Met {
            from,
            ..Default::default()
        }];
    });
    let blocked = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |maille, _| {
            let store = maille.store.as_ref().expect("the account's store");
            crate::blocking::load(store).senders
        })
    };
    maille.update(cx, |maille, cx| {
        maille.selected = FAR;
        assert!(!maille.mails[FAR].loaded);
        maille.toggle_block_from(None, cx);
    });
    settle(cx);
    assert_eq!(blocked(&maille, cx), [format!("t{FAR}@example.com")]);
    maille.update(cx, |maille, cx| maille.undo(cx));
    settle(cx);
    assert!(blocked(&maille, cx).is_empty());
}
