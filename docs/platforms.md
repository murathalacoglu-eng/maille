# Platforms

Maille is built for macOS first. The same code builds for Windows (a work in progress on
the `poc/windows` branch), and Linux is the next system it should run on. This page says how
the app keeps one codebase across them, and what each part does on each system.

## The rule: the app says what, a platform file says how

Screens, settings, mail and keys are written once. Whatever differs between systems sits
behind a small module with one function or type per capability, and the system-specific
code lives in that module only:

- **One module per capability.** The rest of the app calls `folders::data()`,
  `webview::HtmlView::place(...)` or `t!("key")` and never asks which system it is on.
- **`cfg` inside the module, not at the call site.** A screen does not grow
  `#[cfg(target_os = "windows")]` branches. When a capability has no equivalent on a
  system, its module gives a version that does nothing, or the closest fallback, with the
  same signature.
- **A file per platform when the code is large.** `src/webview/` has `mod.rs` (what every
  platform shares, and the contract each one keeps), `macos.rs`, `windows.rs` and
  `other.rs` (the fallback for systems with no version yet). Small differences stay in one
  file with `cfg` on the few lines that differ (`src/folders.rs`).
- **macOS behaviour does not change** to make room for another system. A platform file
  matches the Mac's behaviour with its own system's means. Shared code that is moved out
  of a Mac file must compute the same results (keep or add a test that says so).
- **Tests run on every system's CI.** A test that spells out something that differs by
  system (a key's label, a binding) states the expectation per system, or is marked
  `#[cfg(target_os = "macos")]` with a twin for the others.

Linux runs natively on Wayland in a Wayland session and on X11 in an X11 one (`MAILLE_X11=1`
holds it to X11, through XWayland). The emails are WPE WebKit, rendered offscreen and drawn
by the app (`src/webview/wpe/`), on both. See "Building and testing on Linux" and
"Wayland" below.

## What differs, and where

| Capability | Module | macOS | Windows | Linux |
| --- | --- | --- | --- | --- |
| App folders | `src/folders.rs` | `~/Library/Application Support`, `~/Library/Caches` | `%APPDATA%`, `%LOCALAPPDATA%` | XDG folders |
| Sign-ins | maille-core (`keyring`) | Keychain | Credential Manager | the Secret Service (GNOME Keyring, KWallet) |
| Words that name the computer | `locales/<id>/platform/` (`src/i18n.rs`) | this Mac, the Keychain, ⌘ | this PC, Credential Manager, Ctrl | this computer, the login keyring, Ctrl |
| Key labels | `src/shortcuts.rs` (`shown`, `glyph`) | ⇧⌘B | Ctrl+Shift+B | as Windows |
| `cmd` in key bindings | GPUI (`patches/gpui.patch`) | ⌘ | Ctrl | Ctrl |
| Emails in their own formatting | `src/webview/` | WKWebView | WebView2 | WPE WebKit rendered offscreen and drawn by the app (`wpe/`); Maille's own reader without it |
| Message editor | `src/editor.rs` | WKWebView | WebView2 | WPE WebKit, drawn by the app as the emails are (`webview::wpe::editor`); the plain editor without it |
| System events (links, wake, appearance) | `src/integration.rs`, `src/freedesktop.rs`, `src/network_windows.rs` | AppKit | the network; not yet the rest | logind, NetworkManager, the Settings portal; the appearance from GPUI |
| Notifications | `src/notify.rs`, `src/notify_windows.rs`, `src/freedesktop.rs` | UserNotifications | toasts; a click comes back as a `maille:` link | Desktop Notifications over D-Bus (`freedesktop::notifications`) |
| Unread count on the app's icon | `src/system.rs`, `src/taskbar.rs`, `src/tray_badge_windows.rs`, `src/freedesktop.rs` | the Dock's badge | a red count over the taskbar button and on the tray icon | Unity's LauncherEntry signal (GNOME's dock, KDE, Plank) |
| Open at login | `src/system.rs`, `src/freedesktop.rs` | Login Items | not yet | an XDG autostart entry |
| Sidebar glass | `src/blur.rs`, `src/wallpaper.rs`, `src/wallpaper_windows.rs`, `src/erase.rs` | blurred wallpaper | blurred wallpaper, drawn by the app; flat without transparency effects | the desktop's blur on Wayland, else flat |
| Updates | `src/update.rs`, `src/update_windows.rs` | the DMG, checked by its Developer ID signature | the installer, checked by Maille's own Ed25519 signature | the package manager, or itself for the tarball and the AppImage |
| Apple Contacts | `src/system_contacts.rs` | Contacts framework | none | none |
| Window frame and title bar | `src/main.rs`, `src/csd.rs`, GPUI | the app's own | the system's | the system's; on a Wayland desktop that draws none (GNOME), the app's own |
| One copy running | `src/one_instance.rs` | macOS's own | a named mutex; a second launch hands its `maille:` or `mailto:` link to the first's message-only window (`WM_COPYDATA`), else brings it forward | a Unix socket in `$XDG_RUNTIME_DIR`; a second launch hands over its `mailto:` or `maille://message/` link |
| Another app icon (Settings › Appearance) | `src/app_icon.rs` | the Dock's, kept while closed by the Dock tile plug-in (`macos/DockTile`) | not offered | not offered |
| Icon and version of the program | `build.rs`, `assets/windows/maille.ico` | the bundle (`scripts/bundle-macos.sh`) | resources in maille.exe | the desktop file and icons (`linux/`) |
| Installing | `scripts/bundle-macos.sh`, `windows/installer.iss` | a DMG | an installer for this user (Inno Setup) | a .deb, an .rpm, a tarball and an AppImage (`scripts/bundle-linux.sh`, `scripts/appimage.sh`, `linux/`) |

## Emails in their own formatting

`src/webview/mod.rs` lists what every platform's view must do. How each system does it:

| What | macOS (`macos.rs`) | Windows (`windows.rs`) | Linux, WPE (`wpe/`) |
| --- | --- | --- | --- |
| The mail's scripts | blocked by the page's policy, and the web view's JavaScript off | blocked by the page's policy (JavaScript is on for Maille's own scripts: WebView2 runs none of their listeners without it) | blocked by the page's policy, and WPE's page JavaScript off (`enable-javascript-markup`); Maille's own scripts still run |
| Remote content, forms, `<base>`, `<link>` | blocked by the page's policy (shared) | the same | the same |
| Links | a click goes to the browser, `mailto:` to Maille's composer, nothing else leaves (WebKit's navigation type) | the same (WebView2's `IsUserInitiated`) | the same (WebKit's navigation type and user gesture) |
| Downloads, pop-ups | refused | refused | refused |
| Shown inside its column | a clipping view around the web view | the view window's region | drawn by the app as part of its frame, clipped as anything it draws |
| What the app draws on top (a floating reply) | a mask with a click-through view | a hole in the region (clicks there reach the app) | drawn after the email, over it: no hole |
| The sidebar sliding over it | the clip stops short of it | the region stops short of it | drawn over it |
| Scrolling over it | up and down go to the conversation (AppKit) | the same (the page hands the wheel to the app) | up and down are GPUI's own scroll, left to the conversation; sideways goes to the page |
| Very tall emails | one view as tall as the email | a view at most 4000 pt tall, its page scrolled to the part on screen | as Windows, at most 3000 pt (and 8192 pixels) tall; each frame says where its page was scrolled to and is drawn there |
| Theme | the view's appearance | DevTools media emulation, this view only | WPE's dark-mode setting, which sets `prefers-color-scheme` |
| Darkening light mail | `dark_mail.js` in its own WebKit world, put in for pages to darken | `dark_mail.js` in every page, acting only on a page carrying this view's random mark | as Windows |
| Its picture while things move | WebKit snapshot (TIFF) | WebView2 preview capture (PNG) | none needed: the app draws the email in step |
| Copy, print | WebKit's own | WebView2's own; the print page sets the paper's margins | WebKit's own copy, into the app's clipboard; printing through a PDF and the desktop portal's dialog (`print_linux`) |
| Its process going | reported, the view is made again | the same | the same |
| Right-click | the web view's own menu; on a picture, Maille's Save image as… and Open image stand in for WebKit's (`macos::picture`) | the web view's own menu; on a picture, Maille's Save image as…, Copy image and Open image stand in for WebView2's (`windows::picture`) | Maille's own menu (`Menu::Email`): Open link, Copy link, a picture's items, Copy, Select all; never WebKit's |

WPE's glue (`wpe/glue.c`, and printing's `print_linux/wpe_print.c`) is C, built by
`build.rs` into a shared library, `libmaille_wpe.so`, that links WPE WebKit (`wpe-webkit-2.0`,
`wpe-platform-2.0` and `wpe-platform-headless-2.0` in pkg-config, from `MAILLE_WPE_DIR`
first when it is set) and is left beside the binary. The app opens it at its first web view
(`wpe/loader.rs`), so WebKit costs a launch nothing: from `../lib/maille` (the packages), else
from beside the binary (a build run in place), and only the one of its own build (both carry
an id made from the glue's sources: a package updated while Maille runs replaces the file).
When it can't, the log says why and emails show in Maille's own reader. A build without WPE
WebKit's files still builds, with no web views.
WPE WebKit always runs its web and network processes in bubblewrap, and ends the app when
it can't start them: before the first view, Maille checks that `/usr/bin/bwrap` and
`/usr/bin/xdg-dbus-proxy` are there, that bubblewrap runs, and that the proxy starts with only
the folders WebKit's sandbox gives it (`wpe::sandbox`; on NixOS its libraries are in
`/nix/store`, which is not one of them). If not, it
keeps its own reader and plain editor and says why in the log; it never turns the sandbox
off (with `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS` set by whoever started it, there is
nothing to check).

## Links to an email

A link to an email (`maille://message/<Message-ID>`, core's `docs/links.md`) opens it in a
window of its own (`src/message_links.rs`, from `Event::OpenUrls`). Each system hands it to
Maille as it hands over a `mailto:` link:

- **macOS**: `CFBundleURLTypes` in the bundle's Info.plist names `maille` beside `mailto`
  (`scripts/bundle-macos.sh`); AppKit gives the link to the running app (`on_open_urls`).
- **Windows**: the `maille:` protocol notifications already use (`HKCU\Software\Classes\maille`,
  `notify_windows::register`). A link to an email is opened as a link from any other app
  (`notify_windows::take`), with no key: it only opens. A notification's needs its key.
- **Linux**: `x-scheme-handler/maille` in the desktop file's `MimeType` and the metainfo
  (`linux/`); a second launch hands the link to the running Maille over its socket
  (`one_instance`).

`one_instance::links_in` takes a link to an email as it takes a `mailto:` one, and nothing
else: a link Maille doesn't read only brings it forward.

## Notifications on Windows

`src/notify_windows.rs` gives a toast what the Mac's banner has: the sender and subject, the
sender's picture in a circle, Archive and Mark as Read, one per thread (shown again, it
replaces the one before), grouped by account, taken away when the thread is read or
archived in Maille, and Maille's own chime.

- Maille names itself to Windows at start, for this user (`HKCU`): its toasts' name and
  icon under the id `io.github.murathalacoglu_eng.maille` (the Start menu shortcut carries the same id),
  and the `maille:` link a toast opens. The installer takes both away on uninstall.
- A click opens that link. Windows starts `maille.exe` with it; a second Maille hands it
  to the running one through a message-only window and ends. The link carries a random key
  kept in `%APPDATA%\Maille\notification-key`, and a link without it only brings Maille
  forward, so a web page opening `maille:` links can't archive anything.
- Windows plays only its own sounds for an app outside the Store, so the toast is silent
  and Maille plays `assets/sounds/mail.wav` itself, unless Windows is in Do not disturb, a
  presentation or a full-screen game.
- Settings › Notifications says when Windows has turned Maille's toasts off (Settings ›
  System › Notifications).

## Building and testing on Windows

CI builds, lints and tests on `windows-latest` (`.github/workflows/windows.yml`) and
uploads `maille.exe` (unsigned). Building on a PC needs Rust (MSVC), the Visual Studio Build
Tools, Strawberry Perl and NASM: `cargo build --release --features vendored-openssl`. From a Mac, `cargo xwin clippy --target x86_64-pc-windows-msvc` type-checks
the Windows build without linking it.

### Portable copy

On Windows, Maille can keep everything in one folder of its own instead of `%APPDATA%` and
`%LOCALAPPDATA%`, for someone who wants it on another drive or a USB stick, or who doesn't
want programs in their profile. Each release has `Maille-Portable-<version>.zip` (and
`Maille-Portable.zip`, always the newest): `maille.exe`, `maille-mcp.exe` and an empty file
named `portable`. Unzipped into a folder, Maille keeps its settings and the encrypted mail
store in `Data` in that folder, and the cache, the log and WebView2's files in `Cache`. Or
set `MAILLE_HOME` to an absolute folder, which is then used the same way, with or without
the file. `src/folders.rs` (`portable_root`) decides it once at start; everything that writes
asks `folders::data()` and `folders::cache()`, so nothing else changes, and assistants are
kept out of those folders as out of the usual ones (`src/mcp/local.rs`). It is Windows only:
on a Mac the engine keeps its own folders (`folders::install` tells it none), so the store
would not follow, and Linux has the tarball.

The copy works on this PC, not carried to another. The sign-ins and passwords, and the key
that opens the encrypted store, stay in Windows' Credential Manager, for this Windows user:
on another PC, or as another Windows user, the folder's store can't be opened and its
sign-ins aren't there. Also outside the folder: the `HKCU` entries for notifications and `maille:`
links, and short-lived files in `%TEMP%`. A portable copy doesn't register as a mail app.

The profile's access list keeps `%APPDATA%` to its user, but a portable copy's folders would
inherit theirs from wherever the copy is, and a drive's root lets every signed-in user
change what is in it (`settings.json` names the servers a password is sent to). So at start
`Data` and `Cache` get an access list of their own: this user, the system and
administrators, and no one else (`folders::keep_to_this_user`). That is done once; a folder
whose list is already its own is left as it is. A drive with no access lists (FAT, exFAT)
can't keep one: that goes in the log, the window says so once (`app-portable-unguarded`,
then `Data\unguarded-told` keeps it from saying it again), and the folders are used as they
are.

### Installer

The Inno Setup 6 script in `windows/installer.iss` installs Maille for the signed-in user in
`%LOCALAPPDATA%\Programs\Maille` and adds Maille to
the Start menu (a desktop shortcut if chosen) and to Settings > Apps for uninstalling.
Mail and settings stay in `%APPDATA%\Maille` and are kept when Maille is uninstalled.

- See [Google sign-in](google-oauth.md) for local OAuth configuration.
- Windows needs WebView2 to display HTML messages.

- The installer registers Maille, for this user, as a mail app for `mailto:` links
  (`src/mail_app_windows.rs`): the ProgID `Maille.Url.mailto` under
  `HKCU\Software\Classes` (opening `"maille.exe" "%1"`), its Capabilities under
  `HKCU\Software\Clients\Mail\Maille` with `URLAssociations\mailto` set to that ProgID,
  and the `Maille` value under `HKCU\Software\RegisteredApplications` that points at them.
  Uninstalling takes them away. Windows then lists Maille in Settings › Apps › Default apps,
  but never lets an app make itself the default, so the installer doesn't try: Settings ›
  General › Default mail app opens `ms-settings:defaultapps?registeredAppUser=Maille`, where
  the user picks it, and reads the choice (`UrlAssociations\mailto\UserChoice`) again when
  Maille is back in front. A copy that wasn't installed leaves the row out.
- A link starts `maille.exe` with it. The first Maille opens a composer for it; a second one
  hands it to the Maille already running through the same message-only window a
  notification's `maille:` link takes (`src/notify_windows.rs`, `WM_COPYDATA`), which brings
  that one forward and opens the composer there. Only `mailto:` links up to 8 KB are taken,
  from the arguments and from the window both: nothing else a launch carries is acted on.

To build it on a PC: install Inno Setup 6, put `maille.exe` and `MicrosoftEdgeWebview2Setup.exe`
in a folder, then `ISCC /DAppVersion=<version> /DSourceDir=<folder> windows\installer.iss`.
Signing, when it is set up, signs `maille.exe` before it goes into the installer, and then
the installer.

## Building and testing on Linux

Maille on Linux draws through Wayland in a Wayland session and through X11 in an X11 one:
GPUI is built with both, and connects to `WAYLAND_DISPLAY` when it is set, else to
`DISPLAY` (`src/session.rs`). The emails are WPE WebKit 2.0's, drawn by the app on both
(see "WPE WebKit" below for where it comes from). It is built and tested on Ubuntu 24.04.
The build needs, from apt:

```sh
sudo apt install build-essential pkg-config cmake clang perl libssl-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libx11-xcb-dev \
  libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev \
  libfontconfig-dev libfreetype-dev \
  libglib2.0-dev libsoup-3.0-dev libdbus-1-dev libzstd-dev
```

Then `scripts/gpui-patch.sh sync` once, and `cargo run` or `cargo build --release`, as on a
Mac. OpenSSL comes from the system (`libssl3`): no `vendored-openssl` here.

On X11 the interface's scale comes from `Xft.dpi` (192 is 2×), or `GPUI_X11_SCALE_FACTOR` when set.
Under XWayland with neither, it is 1, as for GTK and Qt apps: XWayland gives each monitor's
physical size, not the scale the desktop was set to (`patches/gpui.patch`).

In a virtual machine with a virtio GPU (render node vendor `0x1af4`: QEMU, UTM), Mesa's virgl
OpenGL driver passes GPUI's surface check but never presents a frame, so the window would stay
empty. `main` sets `LIBGL_ALWAYS_SOFTWARE=1` there (software OpenGL, llvmpipe), unless it is
set already, and logs it (Settings › Diagnostics). A VM Vulkan driver (Venus) is still taken
first when there is one. Physical hardware never reports that vendor, so nothing changes there.

WPE WebKit draws emails with the processor, straight into shared memory: the app reads the
pixels back anyway, and drawing them on the GPU costs tens of megabytes a page. The editor is
drawn on the GPU, and so is an email with 3D transforms or `backdrop-filter`, which the
processor would draw differently (`needs_gpu` in `webview::wpe::view`); such an email's
frames are held to 60 a second (`pace_rendered` in `glue.c`).

That GPU is of WebKit's own choosing unless the app names one, and its choice (Mesa's default
render node) can be the processor's graphics on a PC that also has a graphics card. With more
than one GPU, the app names the windows' one (`webview::wpe::gpu`): `GPUI_DEVICE_ID`'s when
set, else the display server's (GPUI's `compositor_gpu`, Maille's patch). WebKit then hands
frames over as linear ARGB8888 GPU buffers (`glue.c` offers that one format) instead of shared
memory, read the same way. With one GPU nothing is named and frames come in shared memory, as
before. The log says which (`web views' frames come in …`). WebKit's own
`WPE_DRM_DEVICE=/dev/dri/renderD128` forces the GPU-buffer path on any machine, to try it.

### Wayland

In a Wayland session the app's windows are Wayland ones (`hyprctl clients` says
`xwayland: false`, `xprop` can't pick them). `MAILLE_X11=1` (any value but empty or 0) holds
GPUI to X11 instead, through XWayland, to compare the two: only GPUI is told, so a browser
or an attachment's app Maille opens still gets the session's Wayland display. What differs:

| What | X11 (and XWayland) | Wayland |
| --- | --- | --- |
| Emails and the editor | the emails and the message editor WPE's, drawn by the app (`webview::wpe`) | the same WPE emails and editor: its input method through text-input-v3 (GPUI's input handler), its copies with their HTML on the Wayland clipboard, its menu an xdg_popup. Nothing of the app uses X11, so it stays off XWayland |
| Where a window opens | where it was, from `window.json` | where the compositor puts it, at the size it was: a Wayland window can't place itself or learn where it is. Every window is opened at 0, 0 (`ui::app_window`), and the place kept from an X11 session is left in `window.json` as it was |
| Pop-ups (Snooze's menu, text size, address suggestions, Settings' account picker) | windows of their own, placed on the screen | the compositor's pop-ups of the window in front (xdg_popup, `popup::open`), at their place in it, slid back onto the screen at an edge, moving with the window. One that takes the keyboard grabs the pointer as a menu does (a click in another app closes it), and keys pressed in the window under it are passed to it as well, for a desktop that leaves the keyboard there (sway). A click in another of the app's windows closes it (`csd::presses`). The notices and the main menus are drawn in the window, as on X11 |
| Sidebar that hides itself | the pointer from X (`x11::pointer_in`), also past the window's edge | the window's own pointer, and whether it is in the window: one that left fast from near the left edge counts as past it (`autohide::left_by`) |
| A click outside a menu over an email | GPUI sees it, the WPE views being part of the window | GPUI sees it |
| Title bar | the desktop's | the desktop's where it draws one (KDE, Hyprland, sway: GPUI asks for it). GNOME draws none, and there each window draws its own frame (`csd`): dragging the top bar moves it once the pointer has gone 4 points (Wayland's move takes the pointer at once, so a click on a button in the bar would have been lost), a double click maximizes it, a right click opens GNOME's window menu, a 6-point band along the edges resizes it (not when maximized or tiled to that edge), and a close button sits at the right of the top bar, named as the menu's Close Window. Settings and the shortcuts, with no bar of their own, take a press along their top as one |
| Scale | `Xft.dpi`, or each monitor's under XWayland (`patches/gpui.patch`) | each monitor's own, fractional (GPUI's wp-fractional-scale); the X11 patch does not run. A window's last row or column of pixels can be half in it (751 points at 1.5 are 1126.5 pixels): each window draws its colour a point past its edges, under the rest (`ui::backdrop`) |
| The print dialog (the desktop portal's) | over the window that asked, by its X11 id | over the window that asked, by a handle exported for it (xdg-foreign, `print_linux::parent`); the main window when that is a pop-up (`popup::anchored_popup`), which can't be exported. On its own where the desktop exports nothing |
| Bringing the window forward (a second launch, the tray, a notification) | X11 focus | an xdg-activation request with the token of what the person acted on, when there is one (`activation`): a second launch hands over its `XDG_ACTIVATION_TOKEN` (or `DESKTOP_STARTUP_ID`) with its links (`one_instance`), a notification server sends `ActivationToken` before the click, a tray that makes one (KDE's) calls `ProvideXdgActivationToken`. Without one, most compositors mark the window as wanting attention rather than raising it |
| Blur behind the window | none: the windows are opaque (`ui::main_window_background`), and the app draws the blurred desktop picture in the sidebar itself (`wallpaper_windows`) | behind the sidebar only (`erase::sidebar`), where the desktop says it blurs (`gpui_platform_linux::background_blur`, followed as it changes); else as on X11 |

Unchanged on Wayland, through GPUI and D-Bus: the clipboard (and the primary selection),
the input method (text-input-v3), cursor shapes, files dropped on the window, the file
pickers (the desktop portal), the light or dark look (the Settings portal), notifications,
the tray (StatusNotifierItem), the unread count on the dock, and open at login.

CI builds, lints and tests on `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (arm64)
(`.github/workflows/linux.yml`). The tests need no display. Each build packs the .deb, the
.rpm and the tarball, checks the desktop file and the metainfo, installs the .deb to see its
dependencies resolve, and uploads them as `maille-linux-x86_64` and `maille-linux-aarch64`.
`check-rpm` then installs the .rpm in a `fedora:latest` container and checks that every
library the binary and WPE WebKit link resolves. Both checks also open an email of the sample
mail (`scripts/check-opens-email.sh`), as Maille starts without WPE WebKit too. Both jobs that
build take WPE WebKit (below) from its release, checked by the SHA-256 in `linux/wpe.lock`; no
Linux job builds WebKit.

### WPE WebKit

The web views are WPE WebKit's with the WPE Platform API (`wpe-webkit-2.0` and
`wpe-platform-2.0` in pkg-config, WPE 2.50 or newer), which Maille draws itself. Few systems ship it (December 2026):

| System | WPE WebKit | WPE Platform API |
| --- | --- | --- |
| Ubuntu 22.04 | 2.36 (`libwpewebkit-1.0-3`, universe) | no |
| Ubuntu 24.04 and newer | none | no |
| Debian 12 | 2.38 (`libwpewebkit-1.1-0`) | no |
| Debian 13 | 2.48 (`libwpewebkit-2.0-1`) | too old |
| Debian testing and unstable | 2.54 | yes |
| Fedora | none (the package was retired after Fedora 32) | no |
| openSUSE Tumbleweed | 2.54 (`libWPEWebKit-2_0-1`) | yes |
| Arch | 2.54 (`wpewebkit`) | yes |

So Maille builds it, once per WPE version and machine, and every package carries it.
`scripts/wpe-build.sh` downloads the release from wpewebkit.org, checks it by its SHA-256
and by its PGP signature (the keys published at wpewebkit.org/release/verify, in
`linux/wpewebkit/signing-keys.gpg`), applies `patches/wpewebkit-relocatable.patch`, and
builds it with the options in `linux/wpewebkit/maille.cmake`: the WPE Platform API with its
headless platform only (Maille brings its own display), spell checking (Enchant),
accessibility (ATK and AT-SPI), AVIF, WOFF2 and color management, and no GStreamer, audio,
video, WebRTC, gamepads, WebDriver or legacy libwpe. It prints the folder it made:

```
<folder>/lib/libWPEWebKit-2.0.so.1
<folder>/lib/wpe-webkit-2.0/WPEWebProcess, WPENetworkProcess, WPEGPUProcess
<folder>/lib/wpe-webkit-2.0/injected-bundle/libWPEInjectedBundle.so
<folder>/lib/<libraries named differently across systems>   ICU, libxml2, libjpeg, AVIF and its codecs, WOFF2
<folder>/lib/libenchant-2.so.2, <folder>/lib/enchant-2/     Enchant and its Hunspell module (with libhunspell)
<folder>/lib/pkgconfig, <folder>/include                   to build Maille against it
```

The folder moves as a whole. WebKit looks for its helper processes and injected bundle in a
path fixed when it is built; the patch makes it look beside the library it was loaded from
first (`<lib>/wpe-webkit-2.0/`), and lets its sandbox see that folder, so the same build works
in `/usr/lib/maille`, in `~/.local/lib/maille` and inside an AppImage, with no variables and
no working-folder tricks (`WEBKIT_EXEC_PATH` only exists in WebKit's developer builds). Every
file's RUNPATH points inside the folder; what it takes from the system (glibc, GLib, libsoup,
HarfBuzz, fontconfig, the graphics libraries, ATK, GnuTLS through glib-networking)
has the same name on every supported system.

Spell checking needs care. A distribution's Enchant looks for its dictionary modules in that
distribution's own folder (Ubuntu's in `/usr/lib/x86_64-linux-gnu/enchant-2`), so a copy taken
from Ubuntu finds none on Fedora or Arch and spell checking silently does nothing. The script
builds Enchant 2.3.2 (Ubuntu 22.04's, pinned by its SHA-256; Enchant signs nothing) with
its Hunspell module only into the folder, patched (`patches/enchant-relocatable.patch`) to
look for the module beside itself, and for the dictionaries where the system keeps them
(`/usr/share/hunspell` and the XDG data folders, which AppRun keeps). The dictionaries are the system's: the .deb recommends
`hunspell-en-us | hunspell-dictionary` (every Hunspell dictionary provides the latter), the
.rpm `(hunspell-en-US or myspell-en_US)` (Fedora's and openSUSE's names), the PKGBUILD has
`hunspell-en_us` as an optional dependency.

FreeType is the system's too, but not the headers WebKit is built with. FreeType 2.13.0 made
the structs color emoji fonts in the COLRv1 format are read into larger, under the same
library name, so a WebKit built with Ubuntu 22.04's headers (2.11.1) crashed on the first
emoji where the library is newer and the emoji font is COLRv1 (Fedora). The script builds with
FreeType 2.13.3's headers, pinned by their SHA-256, and `patches/wpewebkit-colrv1.patch` stops
a build with older ones and leaves COLRv1 fonts' colors out where the system's library is older
than 2.13 (Ubuntu 22.04, Debian 12), whose own emoji fonts are bitmaps.

It is built once per version, not on every push (a WebKit build takes hours), and pinned:

- `linux/wpe.lock` names the version, its tarball's SHA-256, a build number (a new one for a
  change to the options or the patches), and the SHA-256 of the built folder for each machine.
- Build WebKit locally as shown below. Prebuilt WebKit packages are only available
  if a matching release has been published in this repository.

The WPE 2.0 API always runs the web and network processes in WebKit's bubblewrap sandbox,
with the system's `/usr/bin/bwrap` and `/usr/bin/xdg-dbus-proxy`: the packages depend on
`bubblewrap` and `xdg-dbus-proxy`. bubblewrap needs unprivileged user namespaces; Ubuntu
24.04 and newer allow them only to programs with an AppArmor profile that says so, so the .deb
installs `/etc/apparmor.d/maille` (unconfined, `userns`, as Ubuntu's own profile for
Epiphany).

A package for a system that keeps these programs elsewhere, such as NixOS, builds both WebKit
and Maille for it. Maille's side is three variables, read only when it is built:

| Variable | What | Must match, in the package's WebKit |
| --- | --- | --- |
| `MAILLE_BWRAP` | bubblewrap's absolute path | CMake's `BWRAP_EXECUTABLE` |
| `MAILLE_DBUS_PROXY` | xdg-dbus-proxy's absolute path | CMake's `DBUS_PROXY_EXECUTABLE` |
| `MAILLE_SANDBOX_FOLDERS` | more folders its sandbox shows, separated by colons (`/nix/store`) | a patch to `BubblewrapLauncher.cpp` that binds them, read-only |

They only tell Maille's check what that WebKit does. Setting them does not change WebKit or
open its sandbox: with the prebuilt WebKit, which has the `/usr/bin` paths and does not show
`/nix/store`, the check could pass and the first email would then end the app.

To build Maille against it:

```sh
wpe="$(scripts/wpe-fetch.sh)"     # the pinned build
PKG_CONFIG_PATH="$wpe/lib/pkgconfig" LD_LIBRARY_PATH="$wpe/lib" cargo run
```

To build WPE WebKit itself, as the workflow does, on any machine with Podman or Docker
(`linux/wpewebkit/build-deps.sh` lists what Ubuntu 22.04 needs for it):

```sh
podman run --rm -v "$PWD:/src:ro" -v "$PWD/target/wpe:/work" -w /src -e HOME=/work \
  ubuntu:22.04 bash -c 'linux/wpewebkit/build-deps.sh && scripts/wpe-build.sh /work/wpewebkit'
```

On Arch or openSUSE Tumbleweed, the system's WPE WebKit (`wpewebkit`, `wpewebkit-devel`)
builds and runs Maille with no script. The packs take the `libmaille_wpe.so` beside the
binary, and refuse one of another build; `MAILLE_WPE_DIR` names WPE WebKit's folder (by
default the pinned one, from `scripts/wpe-fetch.sh`). To check a change to the
build script, options or patches, build it in the container as above
(`MAILLE_WPE_KEEP_WORK=1` keeps the build folder, `MAILLE_WPE_RESUME=1` goes on with it after
a failure, and `MAILLE_WPE_JOBS` sets the compile jobs).
