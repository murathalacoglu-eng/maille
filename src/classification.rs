//! Visible, bilingual mail markings. These do not grant access or encrypt a message.
pub const LABELS: [&str; 5] = [
    "TASNİF DIŞI / UNCLASSIFIED",
    "HİZMETE ÖZEL / RESTRICTED / OFFICIAL USE",
    "ÖZEL / CONFIDENTIAL",
    "GİZLİ / SECRET",
    "ÇOK GİZLİ / TOP SECRET",
];

const TEXT: (&str, &str) = ("[CLASSIFICATION-START]", "[CLASSIFICATION-END]");
const HTML: (&str, &str) = ("<!--CLASSIFICATION-START-->", "<!--CLASSIFICATION-END-->");

/// An empty override uses the Outlook description. Never include line breaks in a banner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Labels(pub [String; 5]);

impl Labels {
    pub fn new(values: &[String; 5]) -> Self {
        Self(std::array::from_fn(|i| {
            values[i]
                .trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(120)
                .collect()
        }))
    }

    pub fn get(&self, index: usize) -> &str {
        if self.0[index].is_empty() {
            LABELS[index]
        } else {
            &self.0[index]
        }
    }

    /// Only a complete marking line counts. Do not turn prose into an automatic decision.
    pub fn detect(&self, text: &str) -> Option<u8> {
        fn fold(s: &str) -> String {
            s.replace(['İ', 'ı'], "I")
                .to_uppercase()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        }
        text.lines().find_map(|line| {
            let line = line.trim_start_matches(['>', ' ', '\t']).trim();
            if line.is_empty() || line.len() > 1024 {
                return None;
            }
            let upper = fold(line);
            let mut candidate = upper.as_str();
            loop {
                let fixed = match candidate {
                    "TASNIF DIŞI"
                    | "UNCLASSIFIED"
                    | "NOT CLASSIFIED"
                    | "TASNIF DIŞI / UNCLASSIFIED" => Some(1),
                    "HIZMETE ÖZEL"
                    | "RESTRICTED / OFFICIAL USE"
                    | "HIZMETE ÖZEL / RESTRICTED / OFFICIAL USE" => Some(2),
                    "ÖZEL / CONFIDENTIAL" | "CONFIDENTIAL" | "ÖZEL" => Some(3),
                    "GIZLI / SECRET" | "SECRET" | "GIZLI" => Some(4),
                    "ÇOK GIZLI" | "TOP SECRET" | "ÇOK GIZLI / TOP SECRET" => Some(5),
                    _ => None,
                };
                if fixed.is_some() {
                    return fixed;
                }
                let mut matched = None;
                for (i, custom) in self.0.iter().enumerate() {
                    if !custom.is_empty() && candidate == fold(custom) {
                        if matched.is_some() {
                            return None;
                        }
                        matched = Some(i as u8 + 1);
                    }
                }
                if matched.is_some() {
                    return matched;
                }
                candidate = candidate.split_once(" - ")?.1;
            }
        })
    }

    pub fn caption(&self, organization: &str, level: u8) -> Option<String> {
        if !(1..=5).contains(&level) {
            return None;
        }
        let label = self.get(level as usize - 1);
        let name: String = organization
            .chars()
            .filter(|c| !c.is_control())
            .take(60)
            .collect();
        let name = name.trim();
        Some(if name.is_empty() {
            label.to_owned()
        } else {
            format!("{name} - {label}")
        })
    }
}

pub fn color(level: u8) -> u32 {
    if level >= 4 { 0xc00000 } else { 0x1f3a5f }
}

/// Never remove a quoted message's banner or arbitrary text between forged markers.
fn take_header(labels: &Labels, value: &mut String, html: bool) -> Option<u8> {
    let (start, end) = if html { HTML } else { TEXT };
    let rest = value.trim_start().strip_prefix(start)?;
    let (block, message) = rest.split_once(end)?;
    if block.len() > 4096 {
        return None;
    }
    let line = if html {
        let div = block.trim().strip_prefix("<div ")?.strip_suffix("</div>")?;
        let (_, label) = div.split_once('>')?;
        if label.contains('<') {
            return None;
        }
        label
    } else {
        block.trim()
    };
    if line.contains(['\r', '\n']) {
        return None;
    }
    let level = if html {
        let decoded = line
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&amp;", "&");
        labels.detect(&decoded)?
    } else {
        labels.detect(line)?
    };
    let message = if html {
        message
    } else {
        message
            .strip_prefix("\r\n\r\n")
            .or_else(|| message.strip_prefix("\n\n"))
            .unwrap_or(message)
    };
    *value = message.to_string();
    Some(level)
}

pub fn restore(labels: &Labels, body: &mut String, html: &mut Option<String>) -> Option<u8> {
    let text = take_header(labels, body, false);
    html.as_mut()
        .and_then(|h| take_header(labels, h, true))
        .or(text)
}

pub fn apply(
    labels: &Labels,
    body: &mut String,
    html: &mut Option<String>,
    organization: &str,
    level: u8,
) {
    restore(labels, body, html);
    let Some(line) = labels.caption(organization, level) else {
        return;
    };
    body.insert_str(0, &format!("{}\r\n{line}\r\n{}\r\n\r\n", TEXT.0, TEXT.1));
    if let Some(h) = html {
        let escaped = line
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;");
        h.insert_str(0, &format!(
            r#"{}<div style="font-family:Arial,sans-serif;font-size:9pt;font-weight:600;line-height:1.2;text-align:left;color:#{:06X};text-decoration:underline;margin:0 0 10px 0;padding:0">{escaped}</div>{}"#,
            HTML.0, color(level), HTML.1
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_all_levels_and_formats() {
        for level in 1..=5 {
            let mut body = "  A\nB".to_string();
            let mut html = Some("<p>A</p>".to_string());
            apply(&Labels::default(), &mut body, &mut html, "R&D <A>", level);
            assert_eq!(Labels::default().detect(&body), Some(level));
            assert!(html.as_ref().unwrap().contains("R&amp;D &lt;A&gt;"));
            assert!(html.as_ref().unwrap().contains(if level >= 4 {
                "#C00000"
            } else {
                "#1F3A5F"
            }));
            apply(&Labels::default(), &mut body, &mut html, "", level);
            assert_eq!(body.matches(TEXT.0).count(), 1);
            assert_eq!(html.as_ref().unwrap().matches(HTML.0).count(), 1);
            assert_eq!(
                restore(&Labels::default(), &mut body, &mut html),
                Some(level)
            );
            assert_eq!(body, "  A\nB");
            assert_eq!(html.unwrap(), "<p>A</p>");
        }
    }
    #[test]
    fn accepts_outlook_markings_and_ignores_prose() {
        assert_eq!(
            Labels::default().detect("A - çok gizli / top secret\nGİZLİ / SECRET"),
            Some(5)
        );
        assert_eq!(Labels::default().detect("> A - NOT CLASSIFIED"), Some(1));
        assert_eq!(Labels::default().detect("Bu çok gizli bir not."), None);
        assert_eq!(Labels::default().detect("https://example.com/secret"), None);
        assert_eq!(Labels::default().detect("A - HİZMETE ÖZEL"), Some(2));
    }
    #[test]
    fn removal_keeps_the_quoted_original_and_malformed_blocks() {
        let original = "Hello\n> [CLASSIFICATION-START]\n> TOP SECRET\n> [CLASSIFICATION-END]";
        let mut body = original.to_string();
        apply(&Labels::default(), &mut body, &mut None, "Example", 4);
        apply(&Labels::default(), &mut body, &mut None, "", 0);
        assert_eq!(body, original);
        let mut incomplete = format!("{}\nSECRET\ncontent", TEXT.0);
        assert_eq!(
            restore(&Labels::default(), &mut incomplete, &mut None),
            None
        );
        assert!(incomplete.ends_with("content"));
    }

    #[test]
    fn custom_labels_roundtrip_and_keep_outlook_aliases() {
        let mut values: [String; 5] = Default::default();
        values[1] = "  Ar-Ge - A&B <dahili>  ".into();
        let labels = Labels::new(&values);
        let mut body = "Merhaba".to_owned();
        let mut html = Some("<p>Merhaba</p>".to_owned());
        apply(&labels, &mut body, &mut html, "Şirket", 2);
        assert!(html.as_ref().unwrap().contains("A&amp;B &lt;dahili&gt;"));
        assert_eq!(labels.detect(&body), Some(2));
        assert_eq!(
            labels.detect("> ALDEN - HİZMETE ÖZEL / RESTRICTED / OFFICIAL USE"),
            Some(2)
        );
        assert_eq!(
            labels.detect("> ALDEN - TASNİF DIŞI / UNCLASSIFIED\n> GİZLİ / SECRET"),
            Some(1)
        );
        assert_eq!(restore(&labels, &mut body, &mut html), Some(2));
        assert_eq!(body, "Merhaba");
        assert_eq!(html.as_deref(), Some("<p>Merhaba</p>"));
        assert_eq!(labels.caption("", 0), None);
    }
}
