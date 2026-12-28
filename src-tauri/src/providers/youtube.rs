use url::Url;

pub fn video_url(input: &str) -> Result<String, String> {
    let url = Url::parse(input).map_err(|_| "Link inválido.")?;
    let id = match (url.host_str(), url.path()) {
        (Some("youtu.be"), path) => Some(path.trim_start_matches('/').to_owned()),
        (Some("youtube.com" | "www.youtube.com" | "m.youtube.com"), path) => match path {
            "/watch" => {
                let mut ids = url
                    .query_pairs()
                    .filter(|(key, _)| key == "v")
                    .map(|(_, id)| id.into_owned());
                let id = ids.next();
                if ids.next().is_some() {
                    None
                } else {
                    id
                }
            }
            _ => path
                .strip_prefix("/shorts/")
                .or_else(|| path.strip_prefix("/live/"))
                .map(str::to_owned),
        },
        _ => None,
    };
    let id = id
        .filter(|id| {
            matches!(url.scheme(), "http" | "https")
                && id.len() == 11
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        })
        .ok_or("Cole o link de um vídeo do YouTube.")?;
    Ok(format!("https://www.youtube.com/watch?v={id}"))
}

#[cfg(test)]
mod tests {
    use super::video_url;

    #[test]
    fn accepts_watch_short_live_and_short_links() {
        for input in [
            "https://www.youtube.com/watch?v=Abcdef_1234&t=42",
            "https://youtu.be/Abcdef_1234?si=share",
            "https://m.youtube.com/shorts/Abcdef_1234",
            "https://youtube.com/live/Abcdef_1234",
        ] {
            assert_eq!(
                video_url(input).unwrap(),
                "https://www.youtube.com/watch?v=Abcdef_1234",
                "{input}"
            );
        }
    }

    #[test]
    fn rejects_untrusted_hosts_and_protocols() {
        for input in [
            "https://youtube.com.evil.example/watch?v=Abcdef_1234",
            "https://evil.youtube.com/watch?v=Abcdef_1234",
            "ftp://youtube.com/watch?v=Abcdef_1234",
            "javascript://youtube.com/watch?v=Abcdef_1234",
            "https://youtu.be/too-short",
            "https://youtube.com/watch?v=Abcdef_1234&v=bad",
            "not a URL",
        ] {
            assert!(video_url(input).is_err(), "{input}");
        }
    }
}
