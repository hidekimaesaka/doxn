use url::Url;

pub fn video_url(input: &str) -> Result<String, String> {
    let invalid = || "Cole o link de uma publicação pública do Twitter/X.".to_string();
    let url = Url::parse(input).map_err(|_| invalid())?;
    if url.scheme() != "https"
        || !matches!(
            url.host_str(),
            Some(
                "twitter.com"
                    | "www.twitter.com"
                    | "mobile.twitter.com"
                    | "x.com"
                    | "www.x.com"
                    | "mobile.x.com"
            )
        )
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
    let (user, id, index) = match parts.as_slice() {
        [user, "status", id] => (*user, *id, None),
        [user, "status", id, "video", index] => (*user, *id, Some(*index)),
        _ => return Err(invalid()),
    };
    if user.is_empty()
        || user.len() > 15
        || !user.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || id.is_empty()
        || id.len() > 20
        || !id.bytes().all(|b| b.is_ascii_digit())
        || index.is_some_and(|index| {
            index.len() > 4
                || index.is_empty()
                || !index.bytes().all(|b| b.is_ascii_digit())
                || index.bytes().all(|b| b == b'0')
        })
    {
        return Err(invalid());
    }
    let suffix = index
        .map(|index| format!("/video/{index}"))
        .unwrap_or_default();
    Ok(format!("https://x.com/{user}/status/{id}{suffix}"))
}

#[cfg(test)]
mod tests {
    use super::video_url;

    #[test]
    fn accepts_supported_domains_and_normalizes_links() {
        for host in [
            "twitter.com",
            "www.twitter.com",
            "mobile.twitter.com",
            "x.com",
            "www.x.com",
            "mobile.x.com",
        ] {
            let input = format!("https://{host}/example_1/status/123456789?ref=test");
            assert_eq!(
                video_url(&input).unwrap(),
                "https://x.com/example_1/status/123456789"
            );
        }
        assert_eq!(
            video_url("https://x.com/example/status/123/video/1?ref=test").unwrap(),
            "https://x.com/example/status/123/video/1"
        );
        assert_eq!(
            video_url("https://twitter.com/example/status/123/video/2").unwrap(),
            "https://x.com/example/status/123/video/2"
        );
    }

    #[test]
    fn rejects_invalid_or_untrusted_links() {
        for input in [
            "http://x.com/user/status/123",
            "https://x.com.evil.test/user/status/123",
            "https://evil.twitter.com/user/status/123",
            "https://x.com/user/status/not-a-number",
            "https://x.com/user",
            "https://x.com/user/status/123/photo/1",
            "https://x.com/user/status/123/video/0",
            "https://x.com/user/status/123/video/bad",
            "https://x.com/user/status/123/video/1/extra",
            "https://user@x.com/user/status/123",
            "https://x.com:444/user/status/123",
        ] {
            assert!(video_url(input).is_err(), "{input}");
        }
    }
}
