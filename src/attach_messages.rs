//! Drop one or more mail rows on an existing draft. Fetch the original RFC 822
//! bytes from each source account, never from the draft's sending account.
use super::drag_threads::DraggedThreads;
use super::*;

struct Original {
    client: std::sync::Arc<mail::Client>,
    thread: String,
    key: String,
    message_id: String,
    subject: String,
    bin: Option<mail::Bin>,
}

impl Original {
    fn read(self) -> anyhow::Result<mail::OutgoingFile> {
        let (key, message_id) = if self.key.is_empty() {
            // A conversation row can be dragged before the reader has opened it.
            // Match its current Message-ID when known, never silently switch messages.
            let message = self
                .client
                .thread(&self.thread)?
                .into_iter()
                .filter(|m| !m.draft && m.bin == self.bin)
                .filter(|m| {
                    self.message_id.is_empty()
                        || self.message_id.trim_matches(['<', '>'])
                            == m.message_id.trim_matches(['<', '>'])
                })
                .max_by_key(|m| m.timestamp_ms)
                .ok_or_else(|| anyhow::anyhow!("missing original"))?;
            (message.key, message.message_id)
        } else {
            (self.key, self.message_id)
        };
        anyhow::ensure!(!key.is_empty(), "missing key");
        let bytes =
            super::reading::download_found(&*self.client, &key, &message_id, mail::ORIGINAL)?;
        anyhow::ensure!(!bytes.is_empty(), "empty message");
        Ok(as_file(&self.subject, bytes))
    }
}

fn as_file(subject: &str, bytes: Vec<u8>) -> mail::OutgoingFile {
    mail::OutgoingFile {
        name: super::raw_source::eml_filename(subject, "message"),
        mime: "message/rfc822".to_owned(),
        bytes,
    }
}

fn fits(used: u64, files: &[mail::OutgoingFile]) -> bool {
    files
        .iter()
        .fold(used, |n, f| n.saturating_add(f.bytes.len() as u64))
        <= mail::ATTACHMENT_LIMIT
}

/// Which window actually receives a mail drag. A different app over a folder
/// must never let the folder behind it consume the same release.
enum Destination {
    Main,
    Composer(u64),
    Elsewhere,
}

#[cfg(all(windows, not(test)))]
mod native {
    use super::*;
    use windows::Win32::Foundation::{HWND, POINT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{
        GA_ROOT, GetAncestor, GetForegroundWindow, HWND_TOP, IsIconic, IsWindowVisible,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, WindowFromPoint,
    };

    fn hwnd(handle: gpui::AnyWindowHandle, cx: &mut App) -> Option<HWND> {
        handle
            .update(cx, |_, window, _| crate::popup::hwnd(window))
            .ok()
            .flatten()
    }

    // Clicking the list brings its window ahead of a detached draft. Raise
    // only visible Maille draft windows, leaving mouse capture on the list.
    pub(super) fn show_drafts(owner: &Maille, source: &Window, cx: &mut App) {
        let Some(main) = crate::popup::hwnd(source) else {
            return;
        };
        let mut desks = owner.composers_in_windows();
        desks.sort_by_key(|(_, serial)| *serial);
        for (handle, _) in desks {
            let Some(target) = hwnd(handle, cx) else {
                continue;
            };
            // SAFETY: the handles are borrowed from our own live GPUI windows on the UI thread.
            unsafe {
                if GetForegroundWindow() == main
                    && IsWindowVisible(target).as_bool()
                    && !IsIconic(target).as_bool()
                {
                    let _ = SetWindowPos(
                        target,
                        Some(HWND_TOP),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }

    pub(super) fn target(
        owner: &Maille,
        window: &Window,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut App,
    ) -> Destination {
        let Some(main) = crate::popup::hwnd(window) else {
            return Destination::Main;
        };
        let physical = |p: gpui::Pixels| (f32::from(p) * window.scale_factor()).round() as i32;
        let mut point = POINT {
            x: physical(at.x),
            y: physical(at.y),
        };
        // SAFETY: the point is local to this live window. Use physical screen
        // coordinates across monitors, and follow WebView2 child windows up to their root.
        let root = unsafe {
            if !ClientToScreen(main, &mut point).as_bool() {
                return Destination::Elsewhere;
            }
            GetAncestor(WindowFromPoint(point), GA_ROOT)
        };
        if root == main {
            return Destination::Main;
        }
        for (handle, serial) in owner.composers_in_windows() {
            if hwnd(handle, cx) == Some(root) {
                return Destination::Composer(serial);
            }
        }
        Destination::Elsewhere
    }
}

impl Maille {
    pub(super) fn start_mail_drag(
        &mut self,
        dragged: &DraggedThreads,
        _window: &Window,
        _cx: &mut Context<Self>,
    ) {
        self.dragging_files = None;
        self.dragging_mail = Some(dragged.clone());
        #[cfg(all(windows, not(test)))]
        native::show_drafts(self, _window, _cx);
    }

    fn mail_destination(
        &self,
        window: &Window,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut App,
    ) -> Destination {
        #[cfg(all(windows, not(test)))]
        let target = native::target(self, window, at, cx);
        #[cfg(any(not(windows), test))]
        let target = match self.composer_at(window.bounds().origin + at, cx) {
            Some((_, serial)) => Destination::Composer(serial),
            None if gpui::Bounds::new(gpui::point(px(0.), px(0.)), window.viewport_size())
                .contains(&at) =>
            {
                Destination::Main
            }
            None => Destination::Elsewhere,
        };
        if matches!(target, Destination::Main)
            && let Some(serial) = self.desk_serial(None)
            && let Some(card) = self.composers().find(|c| c.serial == serial)
            && card
                .mail_drop_rect
                .get()
                .is_some_and(|rect| rect.contains(&at))
        {
            return Destination::Composer(serial);
        }
        target
    }

    /// The list owns mouse capture even beyond the client area. Handle release
    /// before a covered sidebar row or the native editor can swallow the drop.
    pub(super) fn mail_drag_release(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let owner = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let owner = owner.clone();
                window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
                    if phase != gpui::DispatchPhase::Capture
                        || event.button != gpui::MouseButton::Left
                        || !cx.has_active_drag()
                    {
                        return;
                    }
                    owner
                        .update(cx, |this, cx| {
                            let Some(dragged) = this.dragging_mail.take() else {
                                return;
                            };
                            let target = this.mail_destination(window, event.position, cx);
                            if matches!(target, Destination::Main) {
                                return; // Sidebar drops are still handled by the original folder.
                            }
                            cx.stop_active_drag(window);
                            cx.stop_propagation();
                            if let Destination::Composer(serial) = target {
                                this.attach_messages(&dragged, serial, cx);
                            }
                        })
                        .ok();
                });
            },
        )
        .absolute()
        .size_0()
    }

    fn originals(&self, dragged: &DraggedThreads) -> Option<Vec<Original>> {
        if dragged.drafts || dragged.threads.is_empty() || self.in_scheduled() {
            return None;
        }
        dragged
            .threads
            .iter()
            .map(|(id, account)| {
                let row = self.mails.get(self.row_of(id, account)?)?;
                if row.header.draft {
                    return None;
                }
                Some(Original {
                    client: self.client_for(Some(account))?,
                    thread: row.id.clone()?,
                    key: row
                        .message
                        .clone()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| row.header.key.clone()),
                    message_id: row.message_id().unwrap_or_default().to_owned(),
                    subject: row.subject.clone(),
                    bin: row.listed_in,
                })
            })
            .collect()
    }

    pub(super) fn attach_messages(
        &mut self,
        dragged: &DraggedThreads,
        serial: u64,
        cx: &mut Context<Self>,
    ) {
        crate::glide::landed();
        let originals = self.originals(dragged);
        let Some(Some(used)) = self.on_serial(serial, cx, |this, cx| {
            let c = this.compose.as_mut()?;
            if this.compose_ask || c.sending {
                return None;
            }
            if originals.is_none() {
                c.error = Some(t!("compose-mail-failed"));
                cx.notify();
                return None;
            }
            c.attaching_messages += 1;
            c.error = None;
            cx.notify();
            Some(c.used_attachment_bytes())
        }) else {
            return;
        };
        let Some(originals) = originals else { return };
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let mut files = Vec::new();
                    let mut total = used;
                    for source in originals {
                        let file = source.read().map_err(|_| t!("compose-mail-failed"))?;
                        total = total.saturating_add(file.bytes.len() as u64);
                        if total > mail::ATTACHMENT_LIMIT {
                            return Err(t!("compose-too-large"));
                        }
                        files.push(file);
                    }
                    Ok(files)
                })
                .await;
            this.update(cx, |this, cx| {
                this.on_serial(serial, cx, |this, cx| {
                    let Some(c) = &mut this.compose else { return };
                    c.attaching_messages = c.attaching_messages.saturating_sub(1);
                    match result {
                        Ok(files) if fits(c.used_attachment_bytes(), &files) => {
                            c.files.extend(files);
                            c.forgot = None;
                            c.error = None;
                            this.composer_changed(cx);
                        }
                        Ok(_) => c.error = Some(t!("compose-too-large")),
                        Err(message) => c.error = Some(message),
                    }
                    cx.notify();
                });
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_bytes_are_attached_without_reencoding() {
        let bytes = b"Subject: nested\r\nContent-Type: text/plain\r\n\r\nmessage\r\n".to_vec();
        let file = as_file("Re: /Budget?", bytes.clone());
        assert_eq!(file.name, "Re Budget.eml");
        assert_eq!(file.mime, "message/rfc822");
        assert_eq!(file.bytes, bytes);
        let remaining = mail::ATTACHMENT_LIMIT - bytes.len() as u64;
        assert!(fits(remaining, std::slice::from_ref(&file)));
        assert!(!fits(remaining + 1, &[file]));
    }
}
