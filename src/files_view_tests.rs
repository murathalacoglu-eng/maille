//! Files over a real kept store (`MailStore::files`), in GPUI's test app with a server in
//! memory, as `app_tests`.

use super::app_tests::{downloaded, launched_after, wait};
use super::*;
use maille_core::mail::FileKind;
use maille_core::testing::Fake;

fn file(name: &str, mime: &str, key: &str) -> mail::Attachment {
    mail::Attachment {
        message_id: key.into(),
        attachment_id: format!("a-{name}"),
        name: name.into(),
        mime: mime.into(),
        size: 2048,
        rfc_message_id: None,
    }
}

/// A conversation with one file, sent by `sender`, `minutes` ago.
fn with_file(fake: &Fake, id: &str, labels: &[&str], minutes: i64, att: mail::Attachment) {
    let now = chrono::Utc::now().timestamp_millis();
    let mut thread = Fake::thread(id, labels, now - minutes * 60_000);
    thread.has_attachments = Some(true);
    fake.add(thread);
    fake.files.lock().unwrap().insert(id.into(), vec![att]);
}

/// The names of the files listed, in order.
fn names(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    maille.read_with(cx, |n, _| {
        n.files
            .shown
            .iter()
            .map(|f| f.file.attachment.name.clone())
            .collect()
    })
}

/// Waits for the files to be read (in the background, from the store).
fn listed(maille: &Entity<Maille>, cx: &mut gpui::VisualTestContext, count: usize) {
    for _ in 0..200 {
        if names(maille, cx).len() == count {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
        wait(cx, Duration::from_millis(50));
    }
    panic!("{count} files listed, not {:?}", names(maille, cx));
}

#[test]
fn files_lists_the_kept_files_newest_first_filters_them_and_opens_one_at_its_message() {
    let fake = Fake::new("me@example.com");
    with_file(
        &fake,
        "t-plan",
        &["INBOX"],
        30,
        file("Plan.pdf", "application/pdf", "t-plan-1"),
    );
    with_file(
        &fake,
        "t-photo",
        &["INBOX"],
        10,
        file("photo.png", "image/png", "t-photo-1"),
    );
    with_file(
        &fake,
        "t-junk",
        &["TRASH"],
        5,
        file("junk.pdf", "application/pdf", "t-junk-1"),
    );
    with_file(
        &fake,
        "t-old",
        &["INBOX"],
        60,
        file("budget.xlsx", "", "t-old-1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = launched_after(&mut app, std::slice::from_ref(&fake), |_| {
        let mut settings = crate::settings::load();
        settings.keep_mail = maille_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
    });
    // Everything kept, Trash too.
    maille.update(cx, |n, cx| n.select_mailbox(View::Trash, cx));
    for _ in 0..600 {
        if maille.read_with(cx, |n, _| n.fills[&n.account_id].progress().done) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    maille.update(cx, |n, cx| n.select_mailbox(View::Files, cx));
    // Newest first; what is in Trash is left out.
    listed(&maille, cx, 3);
    assert_eq!(names(&maille, cx), ["photo.png", "Plan.pdf", "budget.xlsx"]);
    maille.read_with(cx, |n, _| {
        // Each conversation once, for the reader and the toolbar.
        assert_eq!(n.mails.len(), 3);
        assert!(
            n.files
                .shown
                .iter()
                .all(|f| n.mails[f.row].id.as_deref() == Some(f.file.thread_id.as_str()))
        );
    });

    // PDFs only: the type menu lists every kind there is, with how many.
    maille.update(cx, |n, cx| {
        let t = n.theme();
        let (items, counts) = n.file_kind_items(&t);
        assert_eq!(
            items.len(),
            4,
            "All files, then Images, PDFs and Spreadsheets"
        );
        assert_eq!(counts[0].as_ref(), "3");
        let pdfs = n
            .files
            .kind_items
            .iter()
            .position(|k| *k == Some(FileKind::Pdf))
            .expect("PDFs listed");
        n.pick_file_filter(Menu::FileKinds, pdfs, cx)
    });
    listed(&maille, cx, 1);
    assert_eq!(names(&maille, cx), ["Plan.pdf"]);

    // From someone else: nothing, then everything again.
    maille.update(cx, |n, cx| {
        n.files.filter.from = Some(maille_core::mailstore::FileFrom::Address(
            "nobody@example.com".into(),
        ));
        n.load_files(cx)
    });
    listed(&maille, cx, 0);
    maille.update(cx, |n, cx| n.show_all_files(cx));
    listed(&maille, cx, 3);

    // By name, any case. Back no longer goes to a conversation of the longer list.
    maille.update(cx, |n, cx| {
        n.files_step(1, cx);
        n.files_step(1, cx);
        n.files_step(1, cx);
    });
    maille.update(cx, |n, cx| {
        n.files.filter.name = "PLAN".into();
        n.load_files(cx)
    });
    listed(&maille, cx, 1);
    maille.update(cx, |n, cx| {
        assert!(!n.can_go_back() && !n.can_go_forward());
        n.go_back(cx);
    });
    maille.update(cx, |n, cx| n.show_all_files(cx));
    listed(&maille, cx, 3);

    // K opens the first file's conversation, from the plan's (opened by going back above),
    // then J the next; its card is the one outlined.
    maille.update(cx, |n, cx| n.files_step(-1, cx));
    maille.update(cx, |n, cx| n.files_step(1, cx));
    cx.run_until_parked();
    maille.read_with(cx, |n, _| {
        assert_eq!(n.mails[n.selected].id.as_deref(), Some("t-plan"));
        let plan = &n.files.shown[1].file.attachment;
        assert!(n.file_target(plan));
        assert!(!n.file_target(&n.files.shown[0].file.attachment));
    });

    // No split, nothing open: J lights the first file (the keys are on it).
    maille.update(cx, |n, cx| {
        n.look.no_split = true;
        n.reset_list();
        n.files.cursor = None;
        n.list_cursor = false;
        n.files_step(1, cx);
    });
    maille.read_with(cx, |n, _| {
        assert_eq!(n.file_at_cursor(&n.listed_files()), Some(0));
        assert!(n.list_fills() && n.file_lit(n.files.shown[0].row));
    });
    maille.update(cx, |n, _| n.look.no_split = false);

    // Shift with Down picks files, each ticked, not conversations; X takes one out.
    maille.update(cx, |n, cx| {
        n.files_step(-1, cx);
        n.pick_more(1, cx);
        n.pick_more(1, cx);
    });
    maille.read_with(cx, |n, _| {
        assert_eq!(n.files.picked.len(), 3);
        assert!(n.picked.is_empty());
    });
    maille.update(cx, |n, cx| {
        n.pick_more(-1, cx);
        n.pick_thread(cx);
    });
    maille.read_with(cx, |n, _| assert_eq!(n.files.picked.len(), 1));
    maille.update(cx, |n, cx| {
        n.files.picked.clear();
        cx.notify();
    });

    // No split: a click on a file opens its conversation in the list's place, as a row's
    // click does, not the reader's idle page.
    maille.update(cx, |n, cx| {
        n.look.no_split = true;
        n.reset_list();
        n.click_file(0, gpui::Modifiers::default(), cx);
    });
    cx.run_until_parked();
    maille.read_with(cx, |n, _| {
        assert!(!n.list_open && !n.reader_idle);
        assert_eq!(n.mails[n.selected].id.as_deref(), Some("t-photo"));
        assert!(n.file_target(&n.files.shown[0].file.attachment));
    });

    // Space: with the conversation in the list's place it pages that, as anywhere else.
    maille.update(cx, |n, cx| assert!(!n.files_look(cx)));
    // With the list in view, it looks at the file the keys are on: Quick Look on the
    // Mac; elsewhere a PDF or picture opens in the system's viewer, anything else is shown
    // in its folder, never opened in its own app.
    maille.update(cx, |n, cx| {
        n.look.no_split = false;
        n.reset_list();
        n.files.cursor = None;
        assert!(n.files_look(cx));
        // None lit yet: the first.
        assert_eq!(n.file_at_cursor(&n.listed_files()), Some(0));
        let file = |k: usize| n.files.shown[k].file.attachment.clone();
        let (photo, plan, sheet) = (file(0), file(1), file(2));
        for att in [&photo, &plan, &sheet] {
            assert_eq!(super::files_view::space_fetch(att, true), Fetch::Preview);
        }
        assert_eq!(super::files_view::space_fetch(&photo, false), Fetch::Open);
        assert_eq!(super::files_view::space_fetch(&plan, false), Fetch::Open);
        assert_eq!(super::files_view::space_fetch(&sheet, false), Fetch::Show);
    });
}

#[test]
fn a_launch_left_on_files_lists_them_rather_than_waiting_on_the_loading_screen() {
    let fake = Fake::new("me@example.com");
    with_file(
        &fake,
        "t-plan",
        &["INBOX"],
        30,
        file("Plan.pdf", "application/pdf", "t-plan-1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = launched_after(&mut app, std::slice::from_ref(&fake), |ids| {
        let mut settings = crate::settings::load();
        settings.keep_mail = maille_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
        let place = crate::place::Place::of(&ids[0], View::Files, None).expect("a place");
        crate::place::save(place);
    });
    maille.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::Files);
        assert!(n.status == Status::Ready);
        assert!(n.files.find.is_some(), "its Find field");
    });
    for _ in 0..600 {
        if maille.read_with(cx, |n, _| n.fills[&n.account_id].progress().done) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    maille.update(cx, |n, cx| n.refresh(cx));
    listed(&maille, cx, 1);
}

/// `servers` launched with everything they have kept here, Files not opened yet.
fn all_kept<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<Maille>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, ids, maille, cx) = launched_after(app, servers, |_| {
        let mut settings = crate::settings::load();
        settings.keep_mail = maille_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
    });
    let done = |n: &Maille| {
        let done = |id| n.fills.get(id).is_some_and(|fill| fill.progress().done);
        ids.iter().all(done)
    };
    for _ in 0..600 {
        if maille.read_with(cx, |n, _| done(n)) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    assert!(maille.read_with(cx, |n, _| done(n)), "all kept");
    (one, ids, maille, cx)
}

/// A photo, a plan and a budget, newest first, in three conversations of the Inbox, and a
/// newer one with no file.
fn three_files() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    let mut note = Fake::thread("t-note", &["INBOX"], now - 60_000);
    note.has_attachments = Some(false);
    fake.add(note);
    for (id, minutes, name) in [
        ("t-photo", 10, "photo.png"),
        ("t-plan", 30, "Plan.pdf"),
        ("t-old", 60, "budget.xlsx"),
    ] {
        with_file(
            &fake,
            id,
            &["INBOX"],
            minutes,
            file(name, "", &format!("{id}-1")),
        );
    }
    fake
}

/// The threads archived, trashed or put back on the server, in order.
fn moved(fake: &Fake) -> Vec<(String, String)> {
    let mut asked = fake.asked();
    asked.retain(|(_, what)| !what.starts_with("Mark"));
    asked
}

fn did(thread: &str, what: &str) -> (String, String) {
    (thread.into(), what.into())
}

/// The conversation a key acts on, and the one of the file lit in the list.
fn on_and_lit(
    maille: &Entity<Maille>,
    cx: &mut gpui::VisualTestContext,
) -> (Option<String>, Option<String>) {
    maille.read_with(cx, |n, _| {
        let id = |row: usize| n.mails[row].id.clone();
        let lit = n.file_at_cursor(&n.listed_files());
        let lit = lit.map(|k| n.files.shown[k].row).filter(|&r| n.file_lit(r));
        (
            (!n.aimless()).then(|| id(n.selected)).flatten(),
            lit.and_then(id),
        )
    })
}

#[test]
fn undo_in_files_takes_back_what_was_done_and_nothing_else() {
    let fake = three_files();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = all_kept(&mut app, std::slice::from_ref(&fake));
    // Archived in the Inbox, taken back from Files, which does not list it.
    maille.update(cx, |n, cx| {
        n.select_mailbox_now(View::Inbox, cx);
        n.selected = n.row_of("t-note", &n.account_id.clone()).expect("listed");
        n.open_selected(cx);
        n.mark_done(cx);
        n.select_mailbox(View::Files, cx);
    });
    listed(&maille, cx, 3);
    maille.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    let first = [did("t-note", "Archive"), did("t-note", "Unarchive")];
    assert_eq!(moved(&fake), first);
    listed(&maille, cx, 3);

    // Trashed in Files, which is read again before Undo: with other rows, and with none.
    maille.update(cx, |n, cx| {
        n.click_file(1, gpui::Modifiers::default(), cx);
        n.remove_selected(mail::Change::Trash, cx);
        n.files.filter.name = "budget".into();
        n.load_files(cx);
    });
    cx.run_until_parked();
    maille.update(cx, |n, cx| {
        assert_eq!(n.listed_files().len(), 1);
        n.undo(cx);
        n.show_all_files(cx);
    });
    cx.run_until_parked();
    assert_eq!(
        moved(&fake)[2..],
        [did("t-plan", "Trash"), did("t-plan", "Untrash")]
    );
    maille.read_with(cx, |n, _| assert_eq!(n.listed_files().len(), 3));
}

#[test]
fn the_file_lit_is_of_the_conversation_a_key_acts_on() {
    let fake = three_files();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = all_kept(&mut app, std::slice::from_ref(&fake));
    let same = |id: &str| (Some(id.to_string()), Some(id.to_string()));
    maille.update(cx, |n, cx| {
        n.look.no_split = true;
        n.reset_list();
        n.select_mailbox(View::Files, cx);
    });
    listed(&maille, cx, 3);
    assert_eq!(on_and_lit(&maille, cx), (None, None));
    // No split: J lights the second, and it stays the one as the files are read again.
    maille.update(cx, |n, cx| {
        n.files_step(1, cx);
        n.files_step(1, cx);
    });
    assert_eq!(on_and_lit(&maille, cx), same("t-plan"));
    maille.update(cx, |n, cx| n.load_files(cx));
    cx.run_until_parked();
    assert_eq!(on_and_lit(&maille, cx), same("t-plan"));
    // Ctrl-click (⌘) moves the keys to the file it picks.
    let ctrl = gpui::Modifiers {
        control: true,
        ..Default::default()
    };
    maille.update(cx, |n, cx| n.click_file(2, ctrl, cx));
    assert_eq!(on_and_lit(&maille, cx), same("t-old"));
    // Space too, and Trash takes what is lit; the next is lit after. (Its file counts as on
    // its way already, so none is saved in this computer's Downloads and shown there.)
    maille.update(cx, |n, cx| {
        let key = super::reading::attachment_key(&n.files.shown[2].file.attachment);
        n.attachment_busy.insert(key, Fetch::Show);
        assert!(n.files_look(cx));
    });
    assert_eq!(on_and_lit(&maille, cx), same("t-old"));
    maille.update(cx, |n, cx| n.remove_selected(mail::Change::Trash, cx));
    cx.run_until_parked();
    assert_eq!(moved(&fake), [did("t-old", "Trash")]);
    assert_eq!(on_and_lit(&maille, cx), same("t-plan"));
}

#[test]
fn files_read_again_keep_the_open_conversation_and_leave_out_what_went() {
    let fake = three_files();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = all_kept(&mut app, std::slice::from_ref(&fake));
    maille.update(cx, |n, cx| n.select_mailbox(View::Files, cx));
    listed(&maille, cx, 3);
    // Listed without their messages' text; the one opened reads its own.
    maille.read_with(cx, |n, _| assert!(n.mails.iter().all(|m| !m.loaded)));
    maille.update(cx, |n, cx| n.click_file(1, gpui::Modifiers::default(), cx));
    cx.run_until_parked();
    let open = |n: &Maille| (n.mails[n.selected].id.clone(), n.mails[n.selected].loaded);
    let plan = (Some("t-plan".to_string()), true);
    maille.read_with(cx, |n, _| assert_eq!(open(n), plan));
    // Trashed a moment ago elsewhere here, and not kept so yet: left out.
    maille.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.pending.remove(View::AllMail, &account, "t-photo");
        n.pending.remove(View::Files, &account, "t-photo");
        n.load_files(cx);
    });
    cx.run_until_parked();
    assert_eq!(names(&maille, cx), ["Plan.pdf", "budget.xlsx"]);
    // Still open, its messages here all along.
    maille.read_with(cx, |n, _| {
        assert_eq!(open(n), plan);
        assert!(!n.reader_idle);
    });
    // A filter without it: the reader waits, rather than show the conversation in its place.
    maille.update(cx, |n, cx| {
        n.files.filter.name = "budget".into();
        n.load_files(cx);
    });
    cx.run_until_parked();
    assert_eq!(names(&maille, cx), ["budget.xlsx"]);
    assert_eq!(on_and_lit(&maille, cx), (None, None));
    maille.read_with(cx, |n, _| assert!(n.reader_idle));
}

#[test]
fn new_mail_brings_its_files_while_files_is_open() {
    let fake = three_files();
    let other = Fake::new("home@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = all_kept(&mut app, &[fake.clone(), other]);
    for (view, id, name) in [
        (View::Files, "t-new", "new.pdf"),
        (View::every(View::Files), "t-newer", "newer.pdf"),
    ] {
        let had = match view {
            View::Files => 3,
            _ => 4,
        };
        maille.update(cx, |n, cx| n.select_mailbox(view, cx));
        listed(&maille, cx, had);
        downloaded(&maille, cx);
        with_file(&fake, id, &["INBOX"], 0, file(name, "", &format!("{id}-1")));
        *fake.changes.lock().unwrap() = mail::Changes {
            latest: id.into(),
            threads: vec![id.into()],
            ..Default::default()
        };
        // As the shown account's change feed says so.
        maille.update(cx, |n, cx| {
            n.sync_owed = true;
            n.keep_up(cx);
        });
        cx.run_until_parked();
        let now = names(&maille, cx);
        assert_eq!((now.len(), now[0].as_str()), (had + 1, name));
    }
}

#[test]
fn save_all_goes_on_past_a_file_that_fails_and_keeps_it_picked() {
    let fake = three_files();
    let other = Fake::new("home@example.com");
    // The newest, so the first asked for.
    with_file(
        &other,
        "t-lost",
        &["INBOX"],
        1,
        file("lost.pdf", "", "t-lost-1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, maille, cx) = all_kept(&mut app, &[fake.clone(), other.clone()]);
    maille.update(cx, |n, cx| n.select_mailbox(View::every(View::Files), cx));
    listed(&maille, cx, 4);
    let folder = crate::folders::sandbox().join("cache").join("saved-files");
    std::fs::create_dir_all(&folder).expect("a folder to save in");
    other
        .offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    maille.update(cx, |n, cx| {
        n.save_to = crate::saving::SaveTo {
            folder: Some(folder.clone()),
            ask: false,
        };
        n.files.picked = n.files.shown.iter().map(|f| f.key()).collect();
        n.save_picked(cx);
    });
    cx.run_until_parked();
    let mut saved: Vec<String> = std::fs::read_dir(&folder)
        .expect("the folder")
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    saved.sort();
    assert_eq!(saved, ["Plan.pdf", "budget.xlsx", "photo.png"]);
    maille.read_with(cx, |n, _| {
        let left: Vec<_> = n.files.picked.iter().map(|k| k.2.as_str()).collect();
        assert_eq!(left, ["lost.pdf"]);
        let said = n.notice.clone().expect("said");
        assert!(said.contains('3') && said.contains("lost.pdf"), "{said}");
    });
}
