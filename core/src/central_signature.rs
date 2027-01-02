//! A user-enabled endpoint. No mail credentials, redirects or remote images.
use crate::{http, signature_pictures as pictures};
use anyhow::{Result, ensure};
use std::{io::Read, time::Duration};

pub fn endpoint(input: &str) -> Option<String> {
    let raw = input.trim();
    let url = url::Url::parse(raw).ok()?;
    (raw.len() <= 2048
        && url.scheme() == "https"
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && url.query().is_none()
        && !raw.contains(['\\', '\r', '\n', '\t']))
    .then(|| url.to_string())
}

fn image(status: u16, mime: &str, reader: impl Read) -> Result<Vec<u8>> {
    ensure!(status == 200, "service refused");
    let expected = match mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "image/png" => image::ImageFormat::Png,
        "image/jpeg" => image::ImageFormat::Jpeg,
        _ => anyhow::bail!("not a signature"),
    };
    let mut bytes = Vec::new();
    reader
        .take(pictures::MAX_INPUT as u64 + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= pictures::MAX_INPUT && image::guess_format(&bytes)? == expected,
        "invalid signature"
    );
    let (w, h) = image::ImageReader::with_format(std::io::Cursor::new(&bytes), expected)
        .into_dimensions()?;
    ensure!(
        w <= 8192 && h <= 8192 && u64::from(w) * u64::from(h) <= 12_000_000,
        "oversized signature"
    );
    Ok(bytes)
}

fn body(email: &str) -> Result<serde_json::Value> {
    ensure!(crate::mail::is_address(email), "invalid address");
    Ok(serde_json::json!({"email":email}))
}
/// The existing message builder turns this local picture into a related MIME
/// part. Keep its actual pixel dimensions and its HTML dimensions identical.
fn markup(p: &pictures::Kept) -> String {
    let (w, h) = (p.width, p.height);
    let src = pictures::src(&p.id);
    format!(
        r#"<div><img src="{src}" alt="" width="{w}" height="{h}" style="width:{w}px;height:{h}px;display:block"></div>"#
    )
}

pub fn fetch(url: &str, email: &str) -> Result<String> {
    let url = endpoint(url).ok_or_else(|| anyhow::anyhow!("invalid address"))?;
    let reply = http::direct()
        .post(&url)
        .timeout(Duration::from_secs(12))
        .set("Accept", "image/png, image/jpeg")
        .send_json(body(email)?)
        .map_err(|_| anyhow::anyhow!("service unavailable"))?;
    let mime = reply.header("Content-Type").unwrap_or("").to_owned();
    let bytes = image(reply.status(), &mime, reply.into_reader())?;
    let picture = pictures::add(&bytes).map_err(|_| anyhow::anyhow!("invalid image"))?;
    Ok(markup(&picture))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn https_only_and_only_the_chosen_email_is_sent() {
        for bad in [
            "http://example.org/s",
            "https://user:pass@example.org/s",
            "https://example.org/s?key=123",
            "file:///s",
            "https://example.org/s#data",
        ] {
            assert!(endpoint(bad).is_none());
        }
        assert_eq!(
            endpoint(" https://EXAMPLE.org/s ").as_deref(),
            Some("https://example.org/s")
        );
        assert_eq!(
            body("office@example.org").unwrap(),
            serde_json::json!({"email":"office@example.org"})
        );
        assert!(body("broken").is_err());
    }
    #[test]
    fn jpeg_and_png_have_fixed_dimensions_and_never_reference_the_service() {
        for (fmt, mime) in [
            (image::ImageFormat::Png, "image/png"),
            (image::ImageFormat::Jpeg, "image/jpeg"),
        ] {
            let mut out = std::io::Cursor::new(Vec::new());
            image::DynamicImage::new_rgb8(1200, 300)
                .write_to(&mut out, fmt)
                .unwrap();
            let bytes = out.into_inner();
            let data = image(200, mime, bytes.as_slice()).unwrap();
            let (_, width, height) = pictures::prepare(&data).unwrap();
            assert_eq!((width, height), (600, 150));
            let html = markup(&pictures::Kept {
                id: "a".repeat(64),
                width,
                height,
            });
            let clean = crate::signature::clean(&html);
            assert!(
                clean.contains("maille-sig:")
                    && clean.contains("width=\"600\"")
                    && clean.contains("height=\"150\"")
            );
            assert!(!html.contains("https:"));
            assert!(image(302, mime, bytes.as_slice()).is_err());
            assert!(image(200, "text/html", bytes.as_slice()).is_err());
            assert!(image(200, mime, &b"<html>"[..]).is_err());
            assert!(
                image(
                    200,
                    if fmt == image::ImageFormat::Png {
                        "image/jpeg"
                    } else {
                        "image/png"
                    },
                    bytes.as_slice()
                )
                .is_err()
            );
        }
    }
}
