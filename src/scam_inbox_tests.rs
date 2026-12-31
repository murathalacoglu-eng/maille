//! The inbox's kept conversations checked for scams before they are opened
//! (`scam_card::check_inboxes`), in GPUI's test app with a server in memory.

use super::app_tests::launched_with;
use super::*;
use maille_core::testing::Fake;

const THREADS: usize = 12;
/// A row no one has looked at, nor any beside it: it is never read ahead of being opened.
const FAR: usize = 8;

fn settle(cx: &mut gpui::VisualTestContext) {
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
    }
}

fn a_round(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) {
    maille.update(cx, |_, cx| {
        cx.spawn(async move |this, cx| super::scam_card::check_inboxes(&this, cx).await)
            .detach();
    });
    settle(cx);
}

#[test]
fn a_kept_inbox_conversation_is_checked_before_it_is_opened() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..THREADS {
        let mut thread = Fake::thread(&format!("t{i}"), &["INBOX"], now - (i as i64 + 1) * 60_000);
        thread.sender_address = format!("someone{i}@example.org");
        fake.add(thread);
    }
    // A program dressed as a document: the checks warn about it in red.
    fake.files.lock().unwrap().insert(
        format!("t{FAR}"),
        vec![mail::Attachment {
            message_id: format!("t{FAR}-1"),
            attachment_id: "2".into(),
            name: "invoice.pdf.exe".into(),
            mime: "application/octet-stream".into(),
            size: 300,
            rfc_message_id: None,
        }],
    );
    let (_one, _, maille, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    settle(cx);
    maille.read_with(cx, |n, _| {
        let db = n.db_of(&n.account_id).expect("the kept mail");
        for i in 0..THREADS {
            let id = format!("t{i}");
            let messages = mail::Provider::thread(&*fake, &id).expect("its messages");
            assert!(db.keep_thread(&id, messages).expect("kept"));
        }
    });
    let warned = |maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext| {
        maille.read_with(cx, |n, _| {
            assert!(!n.mails[FAR].loaded, "not read ahead");
            (0..THREADS)
                .filter(|&i| n.scam_warned(&n.mails[i]))
                .collect::<Vec<_>>()
        })
    };
    // Its row alone says nothing of its file.
    assert!(warned(&maille, cx).is_empty());
    a_round(&maille, cx);
    assert_eq!(warned(&maille, cx), [FAR]);
    // A sender trusted since: worked out anew, at the next round.
    maille.update(cx, |n, _| *n.scam.borrow_mut() = Default::default());
    assert!(warned(&maille, cx).is_empty());
    a_round(&maille, cx);
    assert_eq!(warned(&maille, cx), [FAR]);
    // A new message in it: checked again once it is kept, not by what was found before.
    maille.update(cx, |n, _| {
        n.mails[FAR].row.message_count += 1;
    });
    assert!(warned(&maille, cx).is_empty());
}
