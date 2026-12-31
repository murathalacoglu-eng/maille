# Developing Maille

How to build and run Maille, open any screen directly, work on the engine beside it, and where the code lives. [CONTRIBUTING.md](../CONTRIBUTING.md) has what a good change looks like, and [testing.md](testing.md) how it is tested.

- [Building](#building)
- [Screenshot states](#screenshot-states)
- [Looking at the printed page](#looking-at-the-printed-page)
- [Working on the engine](#working-on-the-engine)
- [Layout](#layout)
- [Sidebar glass](#sidebar-glass)
- [App icon](#app-icon)
- [Desktop widgets](#desktop-widgets)
- [Live tests](#live-tests)

## Building

```sh
scripts/gpui-patch.sh sync
cargo run
```

Maille builds GPUI 0.3.0 with a patch (`patches/gpui.patch`: what GPUI does not do yet and Maille needs, listed at its top). It needs Rust 1.100 or newer. Cargo takes the patched crates from `third_party/gpui/<crate>`, which is not in the repo: `scripts/gpui-patch.sh sync` downloads the published crates, checks their checksums and applies the patch. Run it once after cloning and again when the patch changes; it does nothing when the folder is current, and `run-dev.sh`, `bundle-macos.sh` and CI run it for you. To change the patch, edit `third_party/gpui` and run `scripts/gpui-patch.sh write`; `check` confirms the folder is exactly the crates plus the patch.

The Rust mail engine is included in `core/`. OAuth setup is described in [Google OAuth](google-oauth.md).

Without an account set up, or with `MAILLE_DEMO=1`, Maille runs on built-in sample data and never touches the network. To use a real account in a build of your own, see [Connecting your mail](accounts.md#gmail).

To build the Mac app:

```sh
./scripts/bundle-macos.sh
open target/bundle/Maille.app
```

This builds the release binary and wraps it in `Maille.app` with the app icon. It needs Xcode 26 or newer. The script signs the app with your Developer ID or Apple Development certificate if one is in the keychain (override with `MAILLE_SIGN_IDENTITY`). Signing matters for day-to-day use: macOS ties Keychain permission to the app's signature, so an unsigned build asks for the Keychain after every rebuild. For development, `./scripts/run-dev.sh` builds, signs and runs the debug binary the same way.

GPUI is built with the `runtime_shaders` feature, so Xcode's Metal toolchain is not required.

Apple Contacts works only from the bundled, signed `Maille.app`: macOS asks for Contacts only on behalf of an app whose Info.plist has `NSContactsUsageDescription`, and the hardened runtime needs the `com.apple.security.personal-information.addressbook` entitlement (`scripts/entitlements.plist`, applied by `scripts/sign-macos.sh`). A bare `cargo run` binary has neither, so Settings shows Apple Contacts as not available on this Mac, as it does on Linux.

New-mail notifications show the sender's picture in place of the app's icon, as in Messages, only in a build signed with the Communication Notifications entitlement. That entitlement comes from a provisioning profile: in the Apple Developer portal, turn on Communication Notifications for the `io.github.murathalacoglu_eng.maille` App ID, make a Developer ID provisioning profile for it, and point `MAILLE_PROVISIONING_PROFILE` at the downloaded `.provisionprofile` when running `scripts/bundle-macos.sh` (or `scripts/sign-macos.sh`). The script embeds it and adds the entitlement. Without it the picture shows beside the notification's text instead.

## Screenshot states

`MAILLE_SCREEN=welcome`, `palette` (the command palette), `smart` (smart mailboxes in the sidebar; `smart-open` with one open, `smart-new` and `smart-edit` the sheet one is made or changed in), `palette-move` (Move to; with `MAILLE_SPACES=1` it also lists the inbox of the Space's other account, and `palette-copy` opens it with Copy to clicked), `finder` (the search panel, holding `MAILLE_SEARCH` if set), `zero`, `loading`, `compose`, `compose-suggest`, `compose-account` (a new message with the Add account sheet over it), `send-later` (a new message with Send later's menu open) and `send-later-date` (its calendar), `subscriptions` (and `subscriptions-loading`, `subscriptions-picked`, some ticked, `subscriptions-ask`, the question before they are left, `subscriptions-sending`, `subscriptions-answers`, some to finish by hand, and `subscriptions-done`), `scheduled-toast` (the notice Send later shows, with its View), `draft`, `bulk` (three threads picked), `quick-actions` (the toolbar's quick actions menu; `quick-actions-bulk` with three threads picked), `quick-actions` (the toolbar's quick actions menu; `quick-actions-bulk` with three threads picked), `window`, `more`, `person` (the card of the sender of the open message), `reply` (a reply docked under the open message; `reply-ai` with writing help writing it, `reply-fix` with writing help correcting it, `reply-ask` with writing help improving its formatting, `reply-words` with the field that asks what to change, once that is set up), `ask` (the Ask panel, once writing help is set up; `MAILLE_ASK` holds a question to ask it), `summary` (the sample's summary open over the latest message), `offline`, `snooze`, `snooze-time`, `shortcuts`, `grouped` (mail grouped by sender in the inbox), `grouped-open` (a group's conversations), `account` (and `account-servers`), `update`, `update-download`, `updated`, `up-to-date`, `settings`, `settings-accounts` (and `settings-accounts-picture`, where the first account shows as having a chosen picture, for its ×), `settings-remove`, `settings-appearance`, `settings-grouped` (Appearance, at Group mail by sender), `settings-reading`, `settings-composing` (also `settings-composing-html` and `settings-composing-preview`, on the sample's HTML signature, and `settings-composing-ai`, with writing help's chat open on the signature when writing help is on), `settings-notifications`, `settings-privacy` (`MAILLE_APPLE_CONTACTS=off`, `waiting`, `authorized`, `reading`, `denied`, `denied-off`, `failed` or `restricted` picks the Apple Contacts row's state), `settings-assistants` (Settings › Assistants MCP on sample answers, nothing read; `settings-assistants-files` with Any file chosen, and its warning), `delete-label` (a label two accounts have, asking which to delete it from), `edit-label` (the label sheet editing a label, with a color picked), `settings-shortcuts` (also `settings-shortcuts-record`, `settings-shortcuts-replace`, `settings-shortcuts-search` and `settings-shortcuts-reset`), `settings-quick-actions` (Settings › Shortcuts with a few quick actions; `settings-quick-actions-edit` with the page of one), `settings-quick-actions` (Settings › Shortcuts with a few quick actions; `settings-quick-actions-edit` with the page of one), `settings-about` or `about`, `settings-diagnostics` (Settings › Diagnostics on a sample report, with an account in each state: all kept, downloading, paused after an error, changes waiting, not started, the log shown; `settings-diagnostics-accounts` with the accounts shown too) opens that screen directly on the sample data. `MAILLE_SHORTCUTS_TAB=<n>` switches the shortcuts sheet to tab n a second after it opens. `MAILLE_THEME=light` starts in light mode. `MAILLE_SCROLLBARS=1` starts with scroll bars shown. `MAILLE_SIDEBAR=closed` (or `open`) starts with the sidebar hidden or docked, and `MAILLE_LIST=closed` with the list hidden. `MAILLE_LIST_WIDTH=<px>` sets the list's width. `MAILLE_MAILBOX=sent` (or `starred`, `snoozed`, `scheduled`, `drafts`, `done`, `all`, `important`, `spam`, `trash`, or a Split Inbox tab: `primary`, `updates`, `promotions`, `social`) opens that mailbox first. `MAILLE_OPEN=<row>` opens that thread first. `MAILLE_READER=1` starts in the native reader view. `MAILLE_SEARCH=<query>` starts with a search run. `MAILLE_SHIFT=<px>` moves the window sideways. `MAILLE_NOTIFY_TEST=1` posts one sample notification, to check the setup. `MAILLE_PICTURES=<folder>` gives the sample senders profile pictures from `<folder>/<source>/<address>.png` (`apple`, `business`, `gravatar`, `website` or `google`), following the sources in Settings; sample data never asks the network for pictures.

## Looking at the printed page

The printed page (`src/print.rs`) can be looked at without printing: `MAILLE_PRINT_OUT=<folder> cargo test print_sample -- --ignored` writes the sample thread as a conversation (in its reader text and in its own formatting) and as one message, as HTML files to open in Safari.

## Working on the engine

Edit `core/src` directly. The desktop app uses this local crate and the patched protocol parser under `vendor/imap-proto`.

## Layout

**The Mac app** (`src/`, GPUI):

- `src/theme.rs`: colours for dark and light, fonts, gradients
- `src/theme_json.rs`: a theme as JSON, copied and pasted in Settings › Appearance
- `src/usage.rs`: local platform information
- `src/checking.rs`, `src/arrival.rs`, `src/quitting.rs`: checks for mail, Inbox Zero at launch, and what quitting has to finish
- `src/signature_images.rs`: signature images drawn natively, from the core's downloaded copies
- `src/pictures.rs`: sender pictures in place of initials, from the sources in Settings › Appearance (`maille_core::avatars`)
- `src/webview/`, `src/mail_views.rs`: the locked-down web view (shared rules in `mod.rs`, one file per platform), and the emails in their own formatting inside a conversation
- `src/editor.rs`, `src/editor.html`: the formatted message editor, a system web view running Maille's own page
- `src/app.rs`: the app's state, key actions and the window's layout; the rest of the `Maille` type continues in `accounts.rs`, `mailbox.rs`, `threads.rs`, `labels.rs`, `finder.rs`, `composer.rs`, `outgoing.rs` and `menus.rs`
- `src/sidebar.rs`, `src/list.rs`, `src/reading.rs`, `src/snooze_menu.rs`, `src/palette.rs`: the sidebar, the thread list (with Inbox Zero), the reading pane, the Snooze menu and the command palette
- `src/ask_panel.rs`: the panel beside the mail that finds emails and answers questions about them (its requests are in `src/ai/ask.rs`)
- `src/snooze_parse.rs`: the times typed in the Snooze menu's field (`7d`, `16:30`, `mon 4pm`), read into a moment
- `src/list_look.rs`, `src/when.rs`: the list's layout from Settings › Appearance (Reading pane, Density, Between messages, Preview on two lines, Make unread mail stand out and Account colors, kept in `list.json`), and the date groups and row times
- `src/color_rules.rs`, `src/color_rules_kept.rs`, `src/row_tints.rs`: the color rules and what they match, the saved copy every window reads, and the tint each row of the list has by them
- `src/color_rule_sheet.rs`, `src/color_rule_form.rs`, `src/settings_color_rules.rs`: the sheet behind Color mail like this…, its full form, and the rules in Settings › Appearance
- `src/integration.rs`, `src/system_events.rs`, `src/notify.rs`, `src/system.rs`: what macOS tells the app (links, notification answers, wake, network, appearance, display options) and what the app does with it; notifications, the Dock badge and opening at login
- `src/widgets.rs`, `src/widget_content.rs`, `macos/Widgets/`: the Mac's desktop widgets (see [Desktop widgets](#desktop-widgets))
- `src/settings_window.rs`, `src/message_window.rs`, `src/add_account.rs`: the Settings window, a conversation in a window of its own, and the sheet that adds an IMAP account
- `src/window_frame.rs`, `src/place.rs`: the main window's frame, and the account and mailbox it shows, across launches
- `src/wallpaper.rs`, `src/wallpaper_windows.rs`, `src/blur.rs`: the sidebar's glass (see [Sidebar glass](#sidebar-glass))
- `src/ui.rs`, `src/input.rs`: shared building blocks and the text field
- `src/i18n.rs`, `locales/`: the languages Maille speaks: every word the app shows is a Fluent message in `locales/<id>/` (English in `en-US`), drawn with `t!("key")`; `build.rs` builds the files in (see [Translations](../CONTRIBUTING.md#translations))
- `assets/`: the app icon, bundled Geist fonts (with italics) and Instrument Serif (only for Inbox zero's Classic look) (OFL), the wordmark outlined from Proxima Nova Bold and Lucide-style icons

Code that differs between macOS, Windows and other systems sits behind one module per capability; see [Platforms](platforms.md).

## Sidebar glass

The sidebar is glass over the desktop picture. `src/wallpaper.rs` puts a native layer with the desktop picture, blurred, under the app's drawing, placed where the picture is on screen, so the glass shows the desktop and never another app's window; macOS moves it with the window, so it never lags. Under it, `src/blur.rs` still asks the window server for a backdrop blur, because GPUI's own blurred window mode did not blur on macOS 27. That call is a private API: fine for now, but a risk for App Store review. On Linux a Wayland window can't know where it is on the screen, so the desktop blurs what is behind the sidebar (`ext-background-effect-v1`, or KDE's older protocol); on X11, or where the desktop has no blur or it is off, the sidebar is solid. On Windows the window is opaque, and `src/wallpaper_windows.rs` draws the glass itself: each monitor's desktop picture, blurred once and small, laid faintly over the sidebar's colour where the picture is on screen, and drawn again as the window moves.

## App icon

The source is `assets/maille.svg`. Install `@resvg/resvg-js` and run `node scripts/app-icons.cjs` to regenerate the Windows, Linux, macOS and OAuth assets.

## Desktop widgets

The widgets (`macos/Widgets`, Swift) are a program of their own inside the app, `Contents/PlugIns/MailleWidgets.appex`, that macOS starts when it wants one drawn. `scripts/widgets-macos.sh` builds it, called by `scripts/bundle-macos.sh`, and `scripts/sign-macos.sh` signs it with its own entitlements: macOS runs a widget only in a sandbox, and this one can reach nothing but one socket in Maille's data folder, `widget.sock`. It asks there what to show, and the running app answers (`src/widgets.rs`) with what `src/widget_content.rs` works out. Nothing is worked out until a widget has asked. When what a widget shows changes, the app asks macOS to draw it again, through a small Swift library in `Contents/Frameworks`, as Apple offers that to Swift alone; once the last one is taken off the desktop, it stops working it out. As it opens, the app ends the widgets' program if it is running: it outlives an update, and macOS refuses what the old one draws.

`cargo run` has no widgets and answers none, and macOS runs none from an app left unsigned: without a certificate, bundle it with `MAILLE_SIGN_IDENTITY=-`. Only a build signed by Maille's team can tell its own widgets from another program: any other answers whatever program of yours asks. With sample mail the app does not answer them, so that it never shows in the widgets of the Maille you use; `MAILLE_WIDGETS=1` has it answer, for a copy with a home folder of its own. `/System/Library/CoreServices/WidgetKit Simulator.app` shows a widget at each size without placing it.

## Live tests

The IMAP and SMTP code, in [maille-core](https://github.com/murathalacoglu-eng/maille/tree/main/core), has live tests against local Dovecot and Mailpit servers (OrbStack or Docker); its `docs/testing.md` has the setup.
