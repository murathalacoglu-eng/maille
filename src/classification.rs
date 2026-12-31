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

/// Only a complete marking line counts. Words in a sentence, a URL or CSS cannot set it.
pub fn detect(text: &str) -> Option<u8> {
    text.lines().find_map(|line| {
        let line = line.trim_start_matches(['>', ' ', '\t']).trim();
        if line.len() > 512 {
            return None;
        }
        let upper = line.replace(['İ', 'ı'], "I").to_uppercase();
        let label = upper
            .rsplit_once(" - ")
            .map_or(upper.as_str(), |(_, tail)| tail)
            .trim();
        match label {
            "TASNIF DIŞI" | "UNCLASSIFIED" | "NOT CLASSIFIED" | "TASNIF DIŞI / UNCLASSIFIED" => {
                Some(1)
            }
            "HIZMETE ÖZEL"
            | "RESTRICTED / OFFICIAL USE"
            | "HIZMETE ÖZEL / RESTRICTED / OFFICIAL USE" => Some(2),
            "ÖZEL / CONFIDENTIAL" | "CONFIDENTIAL" => Some(3),
            "GIZLI / SECRET" | "SECRET" => Some(4),
            "ÇOK GIZLI" | "TOP SECRET" | "ÇOK GIZLI / TOP SECRET" => Some(5),
            _ => None,
        }
    })
}

pub fn caption(organization: &str, level: u8) -> Option<String> {
    let label = LABELS.get(usize::from(level.checked_sub(1)?))?;
    let name: String = organization
        .chars()
        .filter(|c| !c.is_control())
        .take(60)
        .collect();
    let name = name.trim();
    Some(if name.is_empty() {
        label.to_string()
    } else {
        format!("{name} - {label}")
    })
}

pub fn color(level: u8) -> u32 {
    if level >= 4 { 0xc00000 } else { 0x1f3a5f }
}

/// Never remove a quoted message's banner or arbitrary text between forged markers.
fn take_header(value: &mut String, html: bool) -> Option<u8> {
    let (start, end) = if html { HTML } else { TEXT };
    let rest = value.trim_start().strip_prefix(start)?;
    let (block, message) = rest.split_once(end)?;
    if block.len() > 1024 {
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
    let level = detect(line)?;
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

pub fn restore(body: &mut String, html: &mut Option<String>) -> Option<u8> {
    let text = take_header(body, false);
    html.as_mut().and_then(|h| take_header(h, true)).or(text)
}

pub fn apply(body: &mut String, html: &mut Option<String>, organization: &str, level: u8) {
    restore(body, html);
    let Some(line) = caption(organization, level) else {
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
            apply(&mut body, &mut html, "R&D <A>", level);
            assert_eq!(detect(&body), Some(level));
            assert!(html.as_ref().unwrap().contains("R&amp;D &lt;A&gt;"));
            assert!(html.as_ref().unwrap().contains(if level >= 4 {
                "#C00000"
            } else {
                "#1F3A5F"
            }));
            apply(&mut body, &mut html, "", level);
            assert_eq!(body.matches(TEXT.0).count(), 1);
            assert_eq!(html.as_ref().unwrap().matches(HTML.0).count(), 1);
            assert_eq!(restore(&mut body, &mut html), Some(level));
            assert_eq!(body, "  A\nB");
            assert_eq!(html.unwrap(), "<p>A</p>");
        }
    }
    #[test]
    fn accepts_outlook_markings_and_ignores_prose() {
        assert_eq!(
            detect("A - çok gizli / top secret\nGİZLİ / SECRET"),
            Some(5)
        );
        assert_eq!(detect("> A - NOT CLASSIFIED"), Some(1));
        assert_eq!(detect("Bu çok gizli bir not."), None);
        assert_eq!(detect("https://example.com/secret"), None);
        assert_eq!(detect("A - HİZMETE ÖZEL"), Some(2));
    }
    #[test]
    fn removal_keeps_the_quoted_original_and_malformed_blocks() {
        let original = "Hello\n> [CLASSIFICATION-START]\n> TOP SECRET\n> [CLASSIFICATION-END]";
        let mut body = original.to_string();
        apply(&mut body, &mut None, "Example", 4);
        apply(&mut body, &mut None, "", 0);
        assert_eq!(body, original);
        let mut incomplete = format!("{}\nSECRET\ncontent", TEXT.0);
        assert_eq!(restore(&mut incomplete, &mut None), None);
        assert!(incomplete.ends_with("content"));
    }
}
