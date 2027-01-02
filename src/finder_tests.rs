//! Search, as a user does it in the app's window: `/`, words typed, the arrow keys and
//! Return in the search panel, Escape to leave the results.

use super::*;
use crate::app::app_tests::{launched_with, rows, wait};
use gpui::VisualTestContext;
use maille_core::testing::Fake;

/// An account whose inbox has `w1`, and whose older mail, out of the inbox, has `old`.
fn server() -> Arc<Fake> {
    let fake = Fake::new("me@work.example");
    fake.add(Fake::thread("w1", &["INBOX"], 2_000));
    fake.add(Fake::thread("old", &[], 1_000));
    fake
}

/// `/` and `words` typed, and long enough for the accounts' own search to answer.
fn search(cx: &mut VisualTestContext, words: &str) {
    cx.simulate_keystrokes("/");
    cx.simulate_input(words);
    wait(cx, Duration::from_secs(2));
}

/// The search panel's results, by thread.
fn hits(maille: &Entity<Maille>, cx: &mut VisualTestContext) -> Vec<String> {
    maille.read_with(cx, |maille, _| {
        maille
            .finder_hits
            .iter()
            .filter_map(|hit| hit.mail.id.clone())
            .collect()
    })
}

/// The thread open in the reading pane, if any.
fn open_thread(maille: &Entity<Maille>, cx: &mut VisualTestContext) -> Option<String> {
    maille.read_with(cx, |maille, _| {
        maille.opened.as_ref()?;
        maille.mails.get(maille.selected)?.id.clone()
    })
}

#[test]
fn a_sender_listed_as_genuine_is_vouched_for_before_their_mail_is_read() {
    let fake = Fake::new("me@work.example");
    for (id, authenticity, at) in [
        ("w1", mail::Authenticity::Pass, 2_000),
        ("w2", mail::Authenticity::Unknown, 1_000),
    ] {
        let mut thread = Fake::thread(id, &["INBOX"], at);
        thread.authenticity = authenticity;
        fake.add(thread);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, &[fake]);
    maille.update(cx, |maille, _| {
        for mail in &mut maille.mails {
            mail.loaded = false;
            mail.header = Default::default();
        }
        maille.cache.clear();
        for (address, authenticity) in [
            ("W1@example.com", mail::Authenticity::Pass),
            ("w2@example.com", mail::Authenticity::Unknown),
        ] {
            assert_eq!(maille.vouched(address), authenticity, "{address}");
        }
    });
}

#[test]
fn the_panel_offers_mail_found_on_the_server_and_return_lists_all_of_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, &[server()]);
    search(cx, "Subject old");
    // Out of the inbox, so found by the account's search, not in the list.
    assert_eq!(hits(&maille, cx), ["old"]);
    assert_eq!(rows(&maille, cx), ["w1"]);
    // Return on the first row, "See all results": the results are the list.
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(1));
    let (open, mailbox) = maille.read_with(cx, |n, _| (n.finder_open, n.mailbox.base()));
    assert!(!open, "the panel closes");
    assert!(mailbox == View::Search);
    assert_eq!(rows(&maille, cx), ["old"]);
    let recent = maille.read_with(cx, |n, _| n.settings.recent_searches.clone());
    assert_eq!(recent, ["Subject old"]);
}

#[test]
fn a_result_picked_with_the_arrow_keys_opens_though_it_is_not_the_first() {
    let fake = server();
    fake.add(Fake::thread("older", &[], 500));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, &[fake]);
    search(cx, "Subject old");
    assert_eq!(hits(&maille, cx), ["old", "older"]);
    // Past "See all results" and the first result, to the second.
    cx.simulate_keystrokes("down down enter");
    wait(cx, Duration::from_secs(1));
    assert_eq!(open_thread(&maille, cx).as_deref(), Some("older"));
}

#[test]
fn escape_leaves_the_results_for_the_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, &[server()]);
    search(cx, "Subject old");
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(1));
    assert_eq!(rows(&maille, cx), ["old"]);
    cx.simulate_keystrokes("escape");
    wait(cx, Duration::from_secs(1));
    let mailbox = maille.read_with(cx, |n, _| n.mailbox.base());
    assert!(mailbox == View::Inbox);
    assert_eq!(rows(&maille, cx), ["w1"]);
}

/// An account whose inbox has a conversation of two messages, `lunch` (`a`, then `b`),
/// from the last few seconds: inside the window of mail kept on this computer.
fn lunch() -> Arc<Fake> {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@work.example");
    fake.add_message("lunch", "a", &["INBOX"], now - 2_000);
    fake.add_message("lunch", "b", &["INBOX"], now - 1_000);
    fake
}

/// The app launched on `lunch`, its conversation opened once (so the kept mail has it, and
/// finds it in a search), then conversations turned off.
fn lunch_as_messages(
    app: &mut gpui::TestAppContext,
    fake: Arc<Fake>,
) -> (
    crate::app::app_tests::OneApp,
    Entity<Maille>,
    &mut VisualTestContext,
) {
    let (one, _, maille, cx) = launched_with(app, &[fake]);
    assert_eq!(rows(&maille, cx), ["lunch"]);
    crate::app::app_tests::open_the_top(cx);
    let found = maille.read_with(cx, |n, _| {
        let db = n.db_of(&n.account_id).expect("the kept mail");
        db.flush(std::time::Instant::now() + Duration::from_secs(3));
        let query = read_query("lunch").expect("a query");
        db.search(&query, 10, |_| None).expect("searched").len()
    });
    assert_eq!(found, 1, "the kept mail finds the conversation");
    maille.update(cx, |maille, cx| maille.set_conversations(false, cx));
    cx.run_until_parked();
    (one, maille, cx)
}

#[test]
fn with_conversations_off_search_lists_messages_never_the_kept_conversations() {
    let mut app = gpui::TestAppContext::single();
    let (_one, maille, cx) = lunch_as_messages(&mut app, lunch());
    let (b, a) = (
        maille_core::mail::message_row_id("lunch", "b"),
        maille_core::mail::message_row_id("lunch", "a"),
    );
    // Before the servers answer, nothing of the kept mail's.
    cx.simulate_keystrokes("/");
    cx.simulate_input("lunch");
    cx.run_until_parked();
    assert!(!hits(&maille, cx).contains(&"lunch".to_string()));
    wait(cx, Duration::from_secs(2));
    assert_eq!(hits(&maille, cx), [b.as_str(), &a]);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!rows(&maille, cx).contains(&"lunch".to_string()));
    wait(cx, Duration::from_secs(1));
    assert_eq!(rows(&maille, cx), [b.as_str(), &a]);
}

#[test]
fn with_conversations_off_offline_search_falls_back_to_the_kept_conversations() {
    let fake = lunch();
    let mut app = gpui::TestAppContext::single();
    let (_one, maille, cx) = lunch_as_messages(&mut app, fake.clone());
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    maille.update(cx, |maille, cx| maille.refresh(cx));
    wait(cx, Duration::from_secs(1));
    assert!(
        maille.read_with(cx, |n, _| n.offline),
        "the app knows it is offline"
    );
    search(cx, "lunch");
    assert_eq!(hits(&maille, cx), ["lunch"]);
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(1));
    assert_eq!(rows(&maille, cx), ["lunch"]);
}

/// Searches for `typed`, no server answering before the kept mail is looked through: what is
/// said meanwhile, then the rows and whether it failed.
fn searched_offline(typed: &str, error: anyhow::Error) -> (bool, Vec<String>, bool) {
    let fake = lunch();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) =
        crate::app::app_tests::launched_with(&mut app, std::slice::from_ref(&fake));
    crate::app::app_tests::downloaded(&maille, cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let loading = maille.update(cx, |maille, cx| {
        // Exercise the server + local fallback path with a partial archive.
        maille.settings.keep_mail = maille_core::mailstore::Window::OneYear;
        maille.search_unkept(typed, None, cx);
        maille.fail(error, cx);
        maille.status == Status::Loading
    });
    wait(cx, Duration::from_secs(2));
    let failed = maille.read_with(cx, |n, _| matches!(n.status, Status::Failed(_)));
    (loading, rows(&maille, cx), failed)
}

#[test]
fn default_complete_archive_answers_offline_without_a_server_search() {
    let fake = lunch();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    crate::app::app_tests::downloaded(&maille, cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    maille.update(cx, |n, cx| {
        assert_eq!(
            n.settings.keep_mail_of(&n.account_id),
            maille_core::mailstore::Window::Everything
        );
        n.search_unkept("lunch", None, cx);
        assert!(!n.searching_here());
    });
    wait(cx, Duration::from_secs(2));
    assert_eq!(rows(&maille, cx), ["lunch"]);
    assert!(!maille.read_with(cx, |n, _| matches!(n.status, Status::Failed(_))));
}

#[test]
fn a_search_says_it_is_looking_until_the_kept_mail_is_looked_through() {
    use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let fake = lunch();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    crate::app::app_tests::downloaded(&maille, cx);
    maille.update(cx, |maille, cx| {
        // A complete archive answers locally without starting a server search.
        maille.settings.keep_mail = maille_core::mailstore::Window::OneYear;
        maille.search_unkept("lunch", None, cx);
        assert!(maille.searching_here());
    });
    wait(cx, Duration::from_secs(2));
    assert!(!maille.read_with(cx, |n, _| n.searching_here()));
    assert_eq!(rows(&maille, cx), ["lunch"]);

    // The servers answered with nothing, and this Mac is still looking.
    screen_reader_on(cx);
    let mut said = |here: Option<(u64, Option<SharedString>)>| {
        maille.update(cx, |maille, cx| {
            maille.mails.clear();
            maille.done.clear();
            maille.search_here = here;
            cx.notify();
        });
        redraw(cx);
        A11yTree::of(cx)
            .find("Status", &t!("search-searching"))
            .is_some()
    };
    assert!(
        said(Some((u64::MAX, None))),
        "not taken for an empty answer"
    );
    assert!(!said(None));
}

#[test]
fn an_offline_search_says_so_only_once_the_kept_mail_has_nothing_either() {
    let offline = || maille_core::mail::Offline.into();
    for error in [offline, || anyhow::anyhow!("no connection")] {
        let (loading, found, failed) = searched_offline("lunch", error());
        assert!(loading, "no error before the kept mail is looked through");
        assert_eq!(found, ["lunch"]);
        assert!(!failed);
        let (loading, found, failed) = searched_offline("nosuchword", error());
        assert!(loading);
        assert!(
            found.is_empty() && failed,
            "then why it could not be searched"
        );
    }
}

#[test]
fn an_offline_search_goes_on_to_the_oldest_mail_kept() {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = ["me@work.example", "me@home.example"].map(Fake::new);
    for n in 0..80 {
        let at = now - 1_000 * (n + 1);
        servers[n as usize % 2].add(Fake::thread(&format!("t{n:02}"), &["INBOX"], at));
    }
    let mut trashed = Fake::thread("trashed", &["TRASH"], now - 500_000);
    trashed.subject = "Subject".into();
    servers[0].add(trashed);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) =
        crate::app::app_tests::launched_after(&mut app, &servers, |ids| {
            crate::app::app_tests::left_on_all_inboxes(&ids[0])
        });
    wait(cx, Duration::from_secs(5));
    maille.read_with(cx, |n, _| {
        let query = read_query("Subject").expect("a query");
        for id in &ids {
            let db = n.db_of(id).expect("its kept mail");
            db.flush(std::time::Instant::now() + Duration::from_secs(3));
            let found = db.search(&query, 100, |_| None).expect("searched").len();
            assert!(found >= 40, "{found} kept");
        }
    });
    for server in &servers {
        (server.offline).store(true, std::sync::atomic::Ordering::SeqCst);
    }
    search(cx, "Subject");
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(2));
    for _ in 0..10 {
        maille.update(cx, |maille, cx| maille.load_more(cx));
        wait(cx, Duration::from_millis(200));
    }
    let all: Vec<String> = (0..80).map(|n| format!("t{n:02}")).collect();
    assert_eq!(rows(&maille, cx), all, "every one, newest first");
    assert!(maille.read_with(cx, |n, _| n.more().is_none()));
}

#[test]
fn a_search_of_every_account_keeps_what_this_mac_found_while_a_server_fails() {
    // Both from the last few seconds: inside the window of mail kept on this computer.
    let now = chrono::Utc::now().timestamp_millis();
    let (work, home) = (Fake::new("me@work.example"), Fake::new("me@home.example"));
    work.add(Fake::thread("w1", &["INBOX"], now - 2_000));
    home.add(Fake::thread("h1", &["INBOX"], now - 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) =
        crate::app::app_tests::launched_after(&mut app, &[work, home.clone()], |ids| {
            crate::app::app_tests::left_on_all_inboxes(&ids[0])
        });
    let found = maille.read_with(cx, |n, _| {
        let db = n.db_of(&ids[1]).expect("the other account's kept mail");
        db.flush(std::time::Instant::now() + Duration::from_secs(3));
        let query = read_query("Subject").expect("a query");
        db.search(&query, 10, |_| None).expect("searched").len()
    });
    assert_eq!(found, 1, "the kept mail finds the other account's thread");
    // That account's server cannot search now (a slow IMAP server that runs out of time
    // fails the same way): the faster one answers alone.
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    search(cx, "Subject");
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(2));
    let mailbox = maille.read_with(cx, |n, _| n.mailbox);
    assert!(mailbox == View::every(View::Search));
    let mut listed = rows(&maille, cx);
    listed.sort();
    assert_eq!(listed, ["h1", "w1"], "what this Mac found stays listed");
}

#[test]
fn a_search_of_every_account_never_finds_another_spaces_kept_mail() {
    // From the last few seconds: inside the window of mail kept on this computer.
    let now = chrono::Utc::now().timestamp_millis();
    let (one, two, home) = (
        Fake::new("me@work.example"),
        Fake::new("team@work.example"),
        Fake::new("me@home.example"),
    );
    one.add(Fake::thread("w1", &["INBOX"], now - 3_000));
    two.add(Fake::thread("w2", &["INBOX"], now - 2_000));
    home.add(Fake::thread("h1", &["INBOX"], now - 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) =
        crate::app::app_tests::launched_after(&mut app, &[one, two, home.clone()], |ids| {
            crate::app::app_tests::left_on_all_inboxes(&ids[0])
        });
    maille.read_with(cx, |n, _| {
        let db = n.db_of(&ids[2]).expect("the home account's kept mail");
        db.flush(std::time::Instant::now() + Duration::from_secs(3));
    });
    // Without Spaces, every account's: the home account's thread too.
    search(cx, "Subject");
    let mut found = hits(&maille, cx);
    found.sort();
    assert_eq!(found, ["h1", "w1", "w2"]);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    // The two work accounts in a Space of their own, shown; the home one in Home.
    maille.update(cx, |n, cx| {
        let work = n.settings.add_space("Home", "Work", None, None);
        n.set_account_space(&ids[0], &work, cx);
        n.set_account_space(&ids[1], &work, cx);
        assert_eq!(n.settings.active_space_id(), work);
        n.select_mailbox(View::ALL_INBOXES, cx);
    });
    wait(cx, Duration::from_secs(1));
    // Only the kept mail could still find it: its server is out of reach.
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    search(cx, "Subject");
    let mut found = hits(&maille, cx);
    found.sort();
    assert_eq!(found, ["w1", "w2"], "never Home's thread");
}

#[test]
fn with_conversations_off_the_panel_finds_kept_messages_older_than_the_list() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@work.example");
    // Older than a page of the inbox, so not in the list or in memory: only the mail
    // kept on this Mac has it.
    fake.add_message("zoo", "zebra", &["INBOX"], now - 100_000);
    for n in 0..listing::PAGE + 5 {
        fake.add_message(
            &format!("t{n}"),
            &format!("m{n}"),
            &["INBOX"],
            now - n as i64 * 1_000,
        );
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, &[fake]);
    maille.update(cx, |maille, cx| maille.set_conversations(false, cx));
    wait(cx, Duration::from_secs(2));
    let zebra = maille_core::mail::message_row_id("zoo", "zebra");
    let shown = maille.read_with(cx, |n, _| {
        n.mails.iter().any(|m| m.id.as_ref() == Some(&zebra))
    });
    assert!(!shown, "the message is past the first page");
    // A word only in its text: the servers' search (by subject) does not find it, as a slow
    // server has found nothing yet.
    search(cx, "zebra");
    assert_eq!(hits(&maille, cx), [zebra.as_str()]);
}

/// An account whose inbox has `w1`, from the last few seconds (kept on this computer), and
/// the search `sender`: the kept mail finds it (its sender is "Sender w1", and the kept
/// mail finds any case, and words starting so), the server's search (by subject, as
/// Gmail's whole words differ from the kept mail's prefixes) does not.
fn found_only_here() -> Arc<Fake> {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@work.example");
    fake.add(Fake::thread("w1", &["INBOX"], now - 1_000));
    fake
}

fn kept_finds(maille: &Entity<Maille>, cx: &mut VisualTestContext, words: &str) -> usize {
    maille.read_with(cx, |n, _| {
        let db = n.db_of(&n.account_id).expect("the kept mail");
        db.flush(std::time::Instant::now() + Duration::from_secs(3));
        let query = read_query(words).expect("a query");
        db.search(&query, 10, |_| None).expect("searched").len()
    })
}

/// Issue 1187: a result opened from the panel, then "No results" a second later.
#[test]
fn a_result_found_on_this_mac_stays_listed_after_opening_it() {
    // Each seed orders the tasks its own way: the kept mail's answer before the server's
    // (as with Gmail, slower than this Mac) in some.
    for seed in 0..10 {
        opened_from_the_panel(seed);
    }
}

fn opened_from_the_panel(seed: u64) {
    eprintln!("seed {seed}");
    let mut app = gpui::TestAppContext::build(gpui::TestDispatcher::new(seed), None);
    let (_one, _, maille, cx) = launched_with(&mut app, &[found_only_here()]);
    assert_eq!(kept_finds(&maille, cx, "sender"), 1);
    search(cx, "sender");
    assert_eq!(hits(&maille, cx), ["w1"]);
    // Past "See all results", the first result.
    cx.simulate_keystrokes("down enter");
    wait(cx, Duration::from_secs(2));
    assert_eq!(
        rows(&maille, cx),
        ["w1"],
        "the result opened is still listed"
    );
    assert_eq!(open_thread(&maille, cx).as_deref(), Some("w1"));
}

/// The same with "See all results": the kept mail's hits, then the server's empty answer.
#[test]
fn results_found_on_this_mac_stay_listed_when_the_server_finds_none() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, maille, cx) = launched_with(&mut app, &[found_only_here()]);
    assert_eq!(kept_finds(&maille, cx, "sender"), 1);
    search(cx, "sender");
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(2));
    assert_eq!(
        rows(&maille, cx),
        ["w1"],
        "what this Mac found stays listed"
    );
}
