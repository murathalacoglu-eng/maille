//! Explicit per-account opt-in. The service URL and authority to post an
//! address are local to this installation and never included in mail backups.
use super::*;
use maille_core::central_signature as service;
use std::collections::HashMap;

#[derive(Clone, serde::Deserialize, serde::Serialize)]
struct Entry {
    email: String,
    url: String,
    signature: String,
    previous: Option<String>,
    updated: u64,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Status {
    Invalid,
    Fetching,
    Failed,
    Ready,
    LocalError,
}
#[derive(Default)]
pub(super) struct Managed {
    entries: HashMap<String, Entry>,
    state: HashMap<String, (u64, Status)>,
    serial: u64,
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
const FILE: &str = "central-signatures.json";
impl Managed {
    pub fn load() -> Self {
        let mut this = Self::default();
        if !cfg!(test) {
            this.entries = crate::folders::data_file(FILE)
                .and_then(|p| std::fs::read(p).ok())
                .and_then(|raw| serde_json::from_slice(&raw).ok())
                .unwrap_or_default();
        }
        this
    }
    fn store(&self) -> bool {
        if cfg!(test) {
            return true;
        }
        let Some(path) = crate::folders::data_file(FILE) else {
            return false;
        };
        serde_json::to_vec(&self.entries)
            .is_ok_and(|data| crate::folders::write_whole(&path, &data).is_ok())
    }
    pub fn url(&self, id: &str, email: &str) -> Option<&str> {
        self.entries
            .get(id)
            .filter(|e| e.email == email)
            .map(|e| e.url.as_str())
    }
    pub fn status(&self, id: &str) -> Option<Status> {
        self.state.get(id).map(|s| s.1)
    }
    pub fn owns(&self, account: &str, signature: &str) -> bool {
        self.entries
            .get(account)
            .is_some_and(|e| e.signature == signature)
    }
    fn begin(&mut self, id: &str) -> u64 {
        self.serial = self.serial.wrapping_add(1);
        self.state
            .insert(id.to_owned(), (self.serial, Status::Fetching));
        self.serial
    }
    fn accepts(&self, id: &str, seq: u64) -> bool {
        self.state.get(id) == Some(&(seq, Status::Fetching))
    }
    pub fn forget(&mut self, id: &str) {
        self.state.remove(id);
        if self.entries.remove(id).is_some() {
            let _ = self.store();
        }
    }
}

impl Maille {
    pub(super) fn stop_central(&mut self, id: &str, cx: &mut Context<Self>) {
        self.central.state.remove(id);
        if let Some(entry) = self.central.entries.remove(id) {
            if !self.central.store() {
                self.central.entries.insert(id.into(), entry);
                self.central
                    .state
                    .insert(id.into(), (0, Status::LocalError));
            } else if self
                .settings
                .signature(&entry.signature)
                .is_some_and(|s| s.account == id && !s.shared)
            {
                let active = self
                    .settings
                    .default_signature(id)
                    .is_some_and(|s| s.id == entry.signature);
                self.settings.delete_signature(&entry.signature);
                if active {
                    let previous = entry
                        .previous
                        .filter(|old| self.settings.signatures_of(id).any(|s| s.id == *old));
                    self.settings.set_default_signature(id, previous.as_deref());
                }
                self.save_settings(cx);
            }
        }
        cx.notify();
    }
    pub(super) fn request_central(
        &mut self,
        id: String,
        input: String,
        manual: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(email) = self.email_of(&id) else {
            return;
        };
        let Some(url) = service::endpoint(&input) else {
            self.central.state.insert(id, (0, Status::Invalid));
            cx.notify();
            return;
        };
        if self.central.status(&id) == Some(Status::Fetching) {
            return;
        }
        let seq = self.central.begin(&id);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (target, address) = (url.clone(), email.clone());
            let result = cx
                .background_executor()
                .spawn(async move { service::fetch(&target, &address) })
                .await;
            this.update(cx, |n, cx| {
                if !n.central.accepts(&id, seq) {
                    return;
                }
                if n.email_of(&id).as_deref() != Some(email.as_str()) {
                    n.central.state.remove(&id);
                    return;
                }
                let state = match result {
                    Ok(html) if n.apply_central(&id, email, url, &html, manual, cx) => {
                        Status::Ready
                    }
                    Ok(_) => Status::LocalError,
                    Err(_) => Status::Failed,
                };
                n.central.state.insert(id, (seq, state));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
    fn apply_central(
        &mut self,
        id: &str,
        email: String,
        url: String,
        html: &str,
        manual: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let old = self.central.entries.get(id).cloned().filter(|e| {
            e.email == email
                && self
                    .settings
                    .signature(&e.signature)
                    .is_some_and(|s| s.account == id && !s.shared)
        });
        if !manual && old.as_ref().is_none_or(|e| e.url != url) {
            return false;
        }
        let previous = self.settings.default_signature(id).map(|s| s.id.clone());
        let before = self.settings.default_signature.clone();
        let entry = if let Some(e) = &old {
            Entry {
                url,
                updated: now(),
                ..e.clone()
            }
        } else {
            let Some(signature) = self.settings.add_signature(id) else {
                return false;
            };
            Entry {
                email,
                url,
                signature,
                previous,
                updated: now(),
            }
        };
        let slot = entry.signature.clone();
        let prior = self.central.entries.insert(id.into(), entry);
        if !self.central.store() {
            if old.is_none() {
                self.settings.delete_signature(&slot);
                self.settings.default_signature = before;
            }
            self.central.entries.remove(id);
            if let Some(e) = prior {
                self.central.entries.insert(id.into(), e);
            }
            return false;
        }
        if let Some(s) = self.settings.signatures.iter_mut().find(|s| s.id == slot) {
            s.name = t!("settings-central-title").to_string();
            s.html = html.into();
            s.picture = None;
        }
        if manual {
            self.settings.set_default_signature(id, Some(&slot));
        }
        self.save_settings(cx);
        true
    }
    pub(super) fn schedule_central(&mut self, cx: &mut Context<Self>) {
        if cfg!(test) || self.is_demo() {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(30))
                    .await;
                if this
                    .update(cx, |n, cx| {
                        let due: Vec<_> = n
                            .central
                            .entries
                            .iter()
                            .filter(|(id, e)| {
                                now().saturating_sub(e.updated) >= 24 * 3600
                                    && n.email_of(id).as_deref() == Some(e.email.as_str())
                                    && n.client_for(Some(id)).is_some()
                                    && n.settings.signature(&e.signature).is_some_and(|s| {
                                        s.account.as_str() == id.as_str() && !s.shared
                                    })
                            })
                            .map(|(id, e)| (id.clone(), e.url.clone()))
                            .collect();
                        for (id, url) in due {
                            n.request_central(id, url, false, cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(3570))
                    .await;
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refreshing_reuses_one_slot_and_disabling_restores_the_prior_default() {
        let fake = maille_core::testing::Fake::new("me@example.org");
        let mut app = gpui::TestAppContext::single();
        let (_one, maille, cx) = super::super::app_tests::signed_in(&mut app, fake);
        maille.update(cx, |n, cx| {
            let id = n.account_id.clone();
            let email = n.email_of(&id).unwrap();
            let prior = n.settings.add_signature(&id).unwrap();
            n.settings.set_default_signature(&id, Some(&prior));
            let before = n.settings.signatures.len();
            for (manual, html) in [(true, "<div>first</div>"), (false, "<div>second</div>")] {
                assert!(n.apply_central(
                    &id,
                    email.clone(),
                    "https://example.org/logo".into(),
                    html,
                    manual,
                    cx
                ));
                assert_eq!(n.settings.signatures.len(), before + 1);
                assert_eq!(n.default_signature_for(&id, None).unwrap().1, html);
            }
            assert!(n.central.url(&id, "other@example.org").is_none());
            n.stop_central(&id, cx);
            assert_eq!(n.settings.signatures.len(), before);
            assert_eq!(n.settings.default_signature(&id).unwrap().id, prior);
        });
    }
    #[test]
    fn late_replies_cannot_replace_a_new_request_or_reactivate_a_disabled_account() {
        let mut m = Managed::default();
        let a = m.begin("a");
        let b = m.begin("b");
        let new = m.begin("a");
        assert!(!m.accepts("a", a) && m.accepts("a", new));
        m.forget("a");
        assert!(!m.accepts("a", new) && m.accepts("b", b));
    }
}
