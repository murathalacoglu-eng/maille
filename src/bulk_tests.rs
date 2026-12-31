//! Acting on picked conversations at once does exactly what acting on them one after the
//! other would: the list on screen, those kept for a return, the counts, what is pending and
//! what Undo knows come out the same (in GPUI's test app, with servers in memory, as
//! `app_tests`).

use super::app_tests::{OneApp, launched_with};
use super::*;
use maille_core::testing::Fake;

/// Made-up choices, the same each time from the same seed.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }
}

/// What is done to the picked conversations.
#[derive(Clone, Copy, Debug)]
enum Action {
    Done,
    Trash,
    Star,
    Unread,
    /// To Work, a label both accounts have: put on, then out of the inbox.
    Move,
    /// Until 2100, out of the inbox.
    Snooze,
    Undo,
}

/// A server with 30 conversations, some of the same ids as another's (`t0` to `t14`), two by
/// two as old as each other, with labels as mail has them.
fn server(email: &str, name: &str, now: i64) -> Arc<Fake> {
    let fake = Fake::new(email);
    let labels = [("work", "Work"), ("blocked", crate::blocking::LABEL)];
    for (id, name) in labels {
        fake.labels.lock().unwrap().push(mail::Label::new(id, name));
    }
    let mut dice = Dice(name.len() as u64);
    for n in 0..30 {
        let id = if n < 15 {
            format!("t{n}")
        } else {
            format!("{name}{n}")
        };
        // Those done already, some of them in Blocked (as the app keeps those out of the
        // inbox), show in Done.
        let mut on = match dice.below(12) {
            0 => vec!["blocked"],
            1 | 2 => vec![],
            _ => vec!["INBOX"],
        };
        for (label, one_in) in [
            ("UNREAD", 2),
            ("STARRED", 3),
            ("work", 4),
            ("DRAFT", 6),
            ("CATEGORY_UPDATES", 5),
        ] {
            if dice.below(one_in) == 0 {
                on.push(label);
            }
        }
        let at = now - 60_000 * (n / 2 + 1) as i64;
        let mut thread = Fake::thread(&id, &on, at);
        (thread.sender, thread.subject) = (format!("{name} from {id}"), format!("{name} on {id}"));
        fake.add(thread);
    }
    fake
}

/// Two accounts signed in, the first shown.
fn two_accounts(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Vec<String>,
    Entity<Maille>,
    &mut gpui::VisualTestContext,
) {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = [
        server("me@work.example", "work", now),
        server("me@home.example", "at-home", now),
    ];
    both_connected(app, &servers)
}

/// Signed in to these two servers' accounts, both connected, the first shown.
pub(super) fn both_connected<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>; 2],
) -> (
    OneApp,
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

/// The action on all of the picked rows, as its key does it.
fn at_once(maille: &mut Maille, action: Action, cx: &mut Context<Maille>) {
    match action {
        Action::Done => maille.mark_done(cx),
        Action::Trash => maille.trash(cx),
        Action::Star => maille.toggle_star(cx),
        Action::Unread => maille.toggle_unread(cx),
        Action::Move => maille.move_selected(labels::MoveTarget::Label("work".into()), cx),
        Action::Snooze => {
            let choice = threads::SnoozeChoice {
                icon: "clock",
                label: String::new(),
                hint: String::new(),
                until_ms: 4_102_444_800_000,
                no_reply: false,
            };
            maille.snooze(choice, cx)
        }
        Action::Undo => maille.undo(cx),
    }
}

/// The same, a row at a time (snoozing is only undone so).
fn one_by_one(maille: &mut Maille, action: Action, cx: &mut Context<Maille>) {
    let rows = maille.targets();
    let take_out = |maille: &mut Maille, change: mail::Change, cx: &mut Context<Maille>| {
        for &row in &rows {
            maille.recount(row, change);
            maille.done[row] = true;
            maille.history.push(row);
            if let Some(key) = maille.undo_key(row) {
                maille.removed_by.insert(key, change);
            }
            maille.sync(row, change, true, cx);
        }
        maille.history_groups.push(rows.len());
        maille.picked.clear();
        maille.selected = maille.visible().first().copied().unwrap_or(0);
        maille.after_removed(cx);
    };
    match action {
        Action::Done => match maille.done_change() {
            Some(change) => take_out(maille, change, cx),
            None => maille.mark_done(cx),
        },
        Action::Trash => take_out(maille, mail::Change::Trash, cx),
        Action::Star => {
            let starred = !rows.iter().all(|&row| maille.mails[row].starred);
            let change = if starred {
                mail::Change::Star
            } else {
                mail::Change::Unstar
            };
            for &row in &rows {
                if maille.mails[row].starred != starred {
                    maille.mails[row].starred = starred;
                    maille.sync(row, change, false, cx);
                }
            }
        }
        Action::Unread => {
            let unread = !rows.iter().all(|&row| maille.mails[row].unread);
            for &row in &rows {
                maille.set_unread(row, unread, cx);
            }
        }
        Action::Move => {
            drop(maille.labelled("work".into(), false, cx));
            for &row in &rows {
                let key = maille.undo_key(row).expect("a listed thread");
                maille.moved.insert(key, "work".into());
            }
            take_out(maille, mail::Change::Archive, cx);
        }
        Action::Snooze => at_once(maille, action, cx),
        Action::Undo => {
            let group = maille.history_groups.pop().unwrap_or(1);
            let ones = std::iter::repeat_n(1, group);
            maille.history_groups.extend(ones);
            for _ in 0..group {
                maille.undo(cx);
            }
        }
    }
}

/// All an action changes here, a line each, to compare: the list, those kept for a return,
/// the counts, what is pending, and what Undo knows. The accounts by their place in `ids`.
fn state(maille: &mut Maille, ids: &[String]) -> Vec<String> {
    fn add<T: std::fmt::Debug>(said: &mut Vec<String>, what: &str, all: impl Iterator<Item = T>) {
        said.extend(all.map(|one| format!("{what} {one:?}")));
    }
    fn row(mail: &Mail) -> (String, Option<String>, bool, bool, Vec<String>) {
        let (id, account) = (mail.id.clone().unwrap_or_default(), mail.account.clone());
        (id, account, mail.starred, mail.unread, mail.labels.clone())
    }
    let mut said = vec![
        format!("{:?} at {:?}", maille.mailbox, maille.selected),
        format!("undo {:?} {:?}", maille.history, maille.history_groups),
    ];
    let rows = maille.mails.iter().map(row).zip(&maille.done).enumerate();
    add(&mut said, "row", rows);
    for (view, mails) in &maille.cache {
        let what = format!("kept {view:?}");
        add(&mut said, &what, mails.iter().map(row).enumerate());
    }
    for (thread, taken) in &maille.pruned {
        let what = format!("pruned {thread:?}");
        add(
            &mut said,
            &what,
            taken.iter().map(|(view, m)| (view, row(m))),
        );
    }
    add(&mut said, "removed by", maille.removed_by.iter());
    add(&mut said, "moved", maille.moved.iter());
    add(&mut said, "left", maille.left_label.iter());
    add(&mut said, "drafted", maille.drafted.iter());
    add(&mut said, "count", maille.counts.iter());
    add(&mut said, "inbox of", maille.account_unread.iter());
    add(&mut said, "elsewhere", maille.unread_elsewhere.iter());
    let snoozes = |list: &[Snooze]| {
        let of = |s: &Snooze| (s.mail.account.clone(), s.thread_id.clone(), s.until_ms);
        list.iter().map(of).collect::<Vec<_>>()
    };
    add(&mut said, "snoozed", snoozes(&maille.snoozed).iter());
    for (account, (_, list)) in &maille.snoozed_away {
        let what = format!("snoozed in {account}");
        add(&mut said, &what, snoozes(list).iter());
    }
    for (account, counts) in &maille.account_counts {
        let what = format!("count of {account}");
        add(&mut said, &what, counts.iter());
    }
    // What is pending, by what it does to a list of every row and to an empty one.
    let shown = maille.account_id.clone();
    for base in [
        View::Inbox,
        View::Updates,
        View::Starred,
        View::Done,
        View::Trash,
        View::AllMail,
    ] {
        let whole = maille.mails.clone();
        for (view, mut mails) in [
            (base, whole.clone()),
            (View::every(base), whole),
            (base, Vec::new()),
        ] {
            let what = format!("pending {view:?} of {}", mails.len());
            let account_of = |m: &Mail| m.account.clone().unwrap_or_else(|| shown.clone());
            let (keep, every) = (|_: &Mail| false, |_: &str| true);
            maille
                .pending
                .apply(view, &shown, &mut mails, false, keep, account_of, every);
            add(&mut said, &what, mails.iter().map(row).enumerate());
        }
    }
    let mut visible = maille.visible();
    visible.sort();
    let one_at_a_time = (0..maille.mails.len() + 1).filter(|&row| maille.is_visible(row));
    assert_eq!(one_at_a_time.collect::<Vec<_>>(), visible);
    for (place, id) in ids.iter().enumerate() {
        for line in &mut said {
            *line = line.replace(id, &format!("account{place}"));
        }
    }
    said.sort();
    said
}

/// A made-up afternoon of actions, and all there was after each, with `act` making them.
fn played(
    seed: u64,
    act: fn(&mut Maille, Action, &mut Context<Maille>),
) -> Vec<(String, Vec<String>)> {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_accounts(&mut app);
    // Both shown once, for their labels.
    for id in [&ids[1], &ids[0]] {
        maille.update(cx, |maille, cx| maille.switch_account(id.clone(), cx));
        cx.run_until_parked();
    }
    // Listed once, and so kept in memory for a return.
    for view in [
        View::Starred,
        View::Done,
        View::AllMail,
        View::every(View::Starred),
        View::every(View::Done),
        View::Inbox,
        View::ALL_INBOXES,
    ] {
        maille.update(cx, |maille, cx| maille.select_mailbox(view, cx));
        cx.run_until_parked();
    }
    let mut dice = Dice(seed);
    let mut said = Vec::new();
    for turn in 0..40 {
        if dice.below(8) == 0 {
            let views = [
                View::ALL_INBOXES,
                View::Inbox,
                View::every(View::Done),
                View::every(View::Trash),
                View::Done,
                View::Starred,
            ];
            let view = views[dice.below(views.len())];
            maille.update(cx, |maille, cx| maille.select_mailbox(view, cx));
            cx.run_until_parked();
        }
        let mut action = [
            Action::Done,
            Action::Trash,
            Action::Star,
            Action::Unread,
            Action::Move,
            Action::Snooze,
            Action::Undo,
            Action::Undo,
            Action::Undo,
        ][dice.below(9)];
        let after = maille.update(cx, |maille, cx| {
            if matches!(action, Action::Trash) && maille.mailbox.base() == View::Trash {
                action = Action::Done;
            }
            // A label is one account's: only its conversations are moved.
            let one = ids[dice.below(2)].clone();
            let moving = matches!(action, Action::Move);
            let mut rows = maille.visible();
            rows.retain(|&row| {
                let its = maille.account_of(&maille.mails[row]) == one;
                dice.below(3) > 0 && (its || !moving)
            });
            let work = maille.labels_of(&one).iter().any(|l| l.id == "work");
            let leaves = moving && work || matches!(action, Action::Snooze);
            if rows.len() < 2 || moving && !work || leaves && !inbox_like(maille.mailbox) {
                action = Action::Undo;
            }
            maille.picked = rows.into_iter().collect();
            act(maille, action, cx);
            maille.picked.clear();
            state(maille, &ids)
        });
        said.push((format!("turn {turn}, {action:?}"), after));
        cx.run_until_parked();
        let answered = maille.update(cx, |maille, _| state(maille, &ids));
        said.push((format!("turn {turn}, answered"), answered));
    }
    said
}

#[test]
fn acting_on_a_selection_does_what_acting_on_each_in_turn_would() {
    let mut undone = 0;
    for seed in 1..=2 {
        let together = played(seed, at_once);
        let each = played(seed, one_by_one);
        assert_eq!(together.len(), each.len());
        for ((turn, together), (_, each)) in together.iter().zip(&each) {
            let only = |here: &[String], there: &[String]| -> Vec<String> {
                here.iter()
                    .filter(|l| !there.contains(l))
                    .cloned()
                    .collect()
            };
            let (at_once, in_turn) = (only(together, each), only(each, together));
            assert!(
                together == each,
                "seed {seed}, {turn}: at once {at_once:#?}, in turn {in_turn:#?}"
            );
        }
        undone += together.iter().filter(|(t, _)| t.ends_with("Undo")).count();
    }
    assert!(undone > 10, "enough was undone: {undone}");
}

#[test]
fn an_action_names_each_of_its_threads_from_its_own_accounts_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = two_accounts(&mut app);
    maille.update(cx, |maille, cx| {
        maille.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    maille.update(cx, |maille, cx| {
        let rows = maille.visible();
        let row = |&row: &usize| {
            let mail = &maille.mails[row];
            let (id, account) = maille.undo_key(row).expect("a listed thread");
            ((account, id), mail.sender.clone(), mail.subject.clone())
        };
        let listed: Vec<_> = rows.iter().map(row).collect();
        maille.picked = rows.into_iter().collect();
        maille.mark_done(cx);
        maille.jobs.open = maille.jobs.first();
        let detail = maille.queue_rows().detail.expect("its threads");
        let items = detail.items.into_iter();
        let named: Vec<_> = items.map(|i| (i.key, i.from, i.subject)).collect();
        assert!(named.len() > 30);
        assert_eq!(named, listed);
    });
}

#[test]
fn undoing_a_snoozed_selection_changes_each_accounts_snoozed_list_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = two_accounts(&mut app);
    maille.update(cx, |maille, cx| {
        maille.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    let snoozed = |maille: &Maille| {
        let away = maille.snoozed_away.get(&ids[1]);
        let (changes, away) = away.map_or((0, 0), |(changes, list)| (*changes, list.len()));
        (changes, away, maille.snoozed.len())
    };
    let before = maille.update(cx, |maille, cx| {
        maille.picked = maille.visible().into_iter().collect();
        at_once(maille, Action::Snooze, cx);
        snoozed(maille)
    });
    assert!(before.1 > 10 && before.2 > 10, "{before:?}");
    cx.run_until_parked();
    let after = maille.update(cx, |maille, cx| {
        maille.undo(cx);
        snoozed(maille)
    });
    assert_eq!(after, (before.0 + 1, 0, 0));
    cx.run_until_parked();
    // Gone from their stores too, for the next launch.
    let kept = maille.read_with(cx, |maille, _| {
        let stores = ids.iter().filter_map(|id| maille.store_of(id));
        let lists = stores.map(|s| s.load::<Vec<Snooze>>(maille_core::snooze::LIST));
        lists
            .map(|list| list.unwrap_or_default().len())
            .collect::<Vec<_>>()
    });
    assert_eq!(kept, [0, 0]);
}
