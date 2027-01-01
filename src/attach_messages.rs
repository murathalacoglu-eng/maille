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

impl Maille {
    pub(super) fn drop_mail_in_window(
        &mut self,
        dragged: &DraggedThreads,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let at = window.bounds().origin + window.mouse_position();
        let Some((_, serial)) = self.composer_at(at, cx) else {
            return false;
        };
        self.attach_messages(dragged, serial, cx);
        true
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
