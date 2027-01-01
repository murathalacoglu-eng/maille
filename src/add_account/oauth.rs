//! One-time local setup for builds without bundled OAuth clients.
use super::*;
use std::io::{ErrorKind, Read};

enum Client {
    Google(gmail::Config),
    Microsoft(crate::microsoft::Config),
}

fn google_file(path: &std::path::Path) -> std::io::Result<Client> {
    const LIMIT: u64 = 64 * 1024;
    let file = std::fs::File::open(path)?;
    let mut json = String::new();
    file.take(LIMIT + 1).read_to_string(&mut json)?;
    if json.len() as u64 > LIMIT {
        return Err(ErrorKind::InvalidInput.into());
    }
    gmail::Config::install_desktop(&json).map(Client::Google)
}

fn explain_import(provider: OAuthSetup, error: std::io::Error) -> SharedString {
    match error.kind() {
        ErrorKind::InvalidInput | ErrorKind::InvalidData => match provider {
            OAuthSetup::Google => t!("accounts-google-invalid"),
            OAuthSetup::Microsoft => t!("accounts-ms-invalid"),
        },
        ErrorKind::AlreadyExists => t!("accounts-client-exists"),
        _ => t!("accounts-setup-failed"),
    }
}

impl Maille {
    pub(super) fn import_oauth_client(&mut self, provider: OAuthSetup, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.busy || sheet.oauth_setup != Some(provider) {
            return;
        }
        sheet.error = None;
        sheet.busy = true;
        let attempt = next_attempt();
        sheet.attempt = attempt;
        cx.notify();

        // Only the explicit Paste action reads the clipboard. Never display or log it.
        let pick = (provider == OAuthSetup::Google).then(|| {
            cx.prompt_for_paths(gpui::PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some(t!("accounts-google-import")),
            })
        });
        let id = (provider == OAuthSetup::Microsoft).then(|| {
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .unwrap_or_default()
        });
        cx.spawn(async move |this, cx| {
            let result = if let Some(pick) = pick {
                match crate::picker::answer(pick.await) {
                    Ok(Some(paths)) if !paths.is_empty() => cx
                        .background_executor()
                        .spawn(async move { google_file(&paths[0]) })
                        .await
                        .map(Some)
                        .map_err(|e| explain_import(provider, e)),
                    Ok(_) => Ok(None),
                    Err(message) => Err(message),
                }
            } else {
                cx.background_executor()
                    .spawn(async move {
                        crate::microsoft::Config::install_desktop(id.as_deref().unwrap_or_default())
                            .map(Client::Microsoft)
                    })
                    .await
                    .map(Some)
                    .map_err(|e| explain_import(provider, e))
            };
            this.update(cx, |this, cx| {
                // The picker may have outlived the sheet. Never start a login in that case.
                let active = this
                    .account_sheet
                    .as_ref()
                    .is_some_and(|s| s.attempt == attempt && s.oauth_setup == Some(provider));
                if let Ok(Some(client)) = &result {
                    match client {
                        Client::Google(config) => this.config = Some(config.clone()),
                        Client::Microsoft(config) => this.microsoft = Some(config.clone()),
                    }
                }
                let Some(sheet) = this.account_sheet.as_mut().filter(|_| active) else {
                    return;
                };
                sheet.busy = false;
                match result {
                    Ok(Some(Client::Google(_))) => this.use_google_sign_in(cx),
                    Ok(Some(Client::Microsoft(_))) => {
                        sheet.oauth_setup = None;
                        this.continue_with_microsoft(cx);
                    }
                    Ok(None) => {}
                    Err(message) => sheet.error = Some(message.into()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
