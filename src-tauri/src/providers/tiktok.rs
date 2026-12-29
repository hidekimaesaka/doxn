use url::Url;

pub fn video_url(input: &str) -> Result<String, String> {
    let invalid = || "Cole o link de um vídeo público do TikTok.".to_string();
    let url = Url::parse(input).map_err(|_| invalid())?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return Err(invalid());
    }
    let parts: Vec<_> = url
        .path()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    match (url.host_str(), parts.as_slice()) {
        (Some("tiktok.com" | "www.tiktok.com"), [user, "video", id])
            if user.starts_with('@')
                && user.len() > 1
                && user.len() <= 25
                && user[1..]
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
                && !id.is_empty()
                && id.len() <= 20
                && id.bytes().all(|b| b.is_ascii_digit()) =>
        {
            Ok(format!("https://www.tiktok.com/{user}/video/{id}"))
        }
        (Some(host @ ("vm.tiktok.com" | "vt.tiktok.com")), [code]) if valid_code(code) => {
            Ok(format!("https://{host}/{code}"))
        }
        (Some("tiktok.com" | "www.tiktok.com"), ["t", code]) if valid_code(code) => {
            Ok(format!("https://www.tiktok.com/t/{code}"))
        }
        _ => Err(invalid()),
    }
}

fn valid_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 32
        && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::video_url;

    #[test]
    fn accepts_and_normalizes_video_and_short_links() {
        for (input, expected) in [
            (
                "https://tiktok.com/@user.name/video/123456789?share=1",
                "https://www.tiktok.com/@user.name/video/123456789",
            ),
            (
                "https://www.tiktok.com/@user_1/video/123/",
                "https://www.tiktok.com/@user_1/video/123",
            ),
            (
                "https://vm.tiktok.com/AbC123/?foo=1",
                "https://vm.tiktok.com/AbC123",
            ),
            (
                "https://vt.tiktok.com/AbC123/",
                "https://vt.tiktok.com/AbC123",
            ),
            (
                "https://tiktok.com/t/AbC123/",
                "https://www.tiktok.com/t/AbC123",
            ),
        ] {
            assert_eq!(video_url(input).unwrap(), expected);
        }
    }

    #[test]
    fn rejects_untrusted_hosts_protocols_and_non_video_paths() {
        for input in [
            "http://www.tiktok.com/@user/video/123",
            "https://tiktok.com.evil.test/@user/video/123",
            "https://evil.tiktok.com/@user/video/123",
            "https://user@www.tiktok.com/@user/video/123",
            "https://www.tiktok.com:444/@user/video/123",
            "https://www.tiktok.com/@user",
            "https://www.tiktok.com/@user/live",
            "https://www.tiktok.com/@user/photo/123",
            "https://www.tiktok.com/@user/video/not-an-id",
            "https://vm.tiktok.com/a/b",
        ] {
            assert!(video_url(input).is_err(), "{input}");
        }
    }
}
