//! A mail service that asks Maille to slow down: the account is left alone for a while,
//! longer each time, and the first load waits it out (in GPUI's test app, with servers in
//! memory, as `app_tests`).

use super::app_tests::launched_with;
use super::*;
use maille_core::testing::Fake;

fn limit() -> anyhow::Error {
    anyhow::Error::new(mail::RateLimited)
}

#[test]
fn a_limit_holds_the_account_back_longer_each_time_until_it_answers() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    maille.update(cx, |maille, cx| {
        // Never a real notification from a test.
        maille.settings.notifications = false;
        maille.feed_checked(&id, Some(&limit()), cx);
        assert_eq!(maille.cooldowns[&id].0, 1);
        let left = maille.cooling_left(&id).expect("held back");
        assert!(left <= first_sync::cool_wait(1) && left > first_sync::cool_wait(1) / 2);
        let Some(menus::Pill::Cooldown { account, left, .. }) = maille.cooldown_pill() else {
            panic!("no cooldown card");
        };
        assert_eq!((account.as_str(), left.is_some()), ("me@example.com", true));

        // Another request's limit while it waits is the same one.
        maille.feed_checked(&id, Some(&limit()), cx);
        assert_eq!(maille.cooldowns[&id].0, 1);

        // One after the wait is the next in a row: twice as long.
        maille.cooldowns.get_mut(&id).expect("held back").1 = std::time::Instant::now();
        maille.feed_checked(&id, Some(&limit()), cx);
        assert_eq!(maille.cooldowns[&id].0, 2);
        assert!(maille.cooling_left(&id).expect("held back") > first_sync::cool_wait(1));

        // An answer ends it, and its card.
        maille.feed_checked(&id, None, cx);
        assert!(maille.cooling_left(&id).is_none() && maille.cooldown_pill().is_none());
    });
}

#[test]
fn offline_ends_a_cooldown_and_another_error_starts_none() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    maille.update(cx, |maille, cx| {
        maille.settings.notifications = false;
        maille.feed_checked(&id, Some(&anyhow::anyhow!("connection reset")), cx);
        assert!(maille.cooldowns.is_empty());
        maille.feed_checked(&id, Some(&limit()), cx);
        maille.feed_checked(&id, Some(&anyhow::Error::new(mail::Offline)), cx);
        assert!(maille.cooldowns.is_empty());
    });
}

#[test]
fn the_first_load_waits_out_a_limit_and_says_why_after_a_while() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, maille, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    maille.update(cx, |maille, cx| {
        maille.settings.notifications = false;
        // Nothing has loaded yet.
        maille.mails.clear();
        maille.status = Status::Loading;

        // Another error is no wait: "Something went wrong".
        assert!(!maille.wait_out_busy(&anyhow::anyhow!("bad password"), cx));

        assert!(maille.wait_out_busy(&limit(), cx));
        assert!(maille.wait_out_busy(&limit(), cx));
        assert!(maille.busy_tries == 2 && maille.status == Status::Loading);
        // The account is held back, as for any other request of it.
        assert!(maille.cooling_left(&id).is_some());
        // Not said at once: a short wait needs no words.
        assert_eq!(maille.busy_note(), None);
        let now = std::time::Instant::now();
        // None on a clock started less than 16 s ago (a machine just booted): the note
        // cannot be waited for then, and is not checked.
        let then = now.checked_sub(Duration::from_secs(16));
        if let Some(then) = then {
            maille.busy_since = Some((then, now));
            assert_eq!(maille.busy_note(), Some(t!("app-loading-rate-limited")));
        }

        // A server too slow to answer is said as that.
        assert!(maille.wait_out_busy(&anyhow::Error::new(crate::checking::TooSlow), cx));
        if then.is_some() {
            assert_eq!(maille.busy_note(), Some(t!("app-loading-slow")));
        }

        // Once loaded, there is nothing to wait out.
        maille.loaded();
        assert_eq!((maille.busy_note(), maille.busy_tries), (None, 0));
        assert!(!maille.wait_out_busy(&limit(), cx));
    });
}
