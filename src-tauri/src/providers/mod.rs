pub mod tiktok;
pub mod twitter;
pub mod youtube;

pub enum Provider {
    YouTube,
    Twitter,
    TikTok,
}

pub fn video_url(input: &str) -> Result<(Provider, String), String> {
    let url = url::Url::parse(input).map_err(|_| "Link inválido.")?;
    match url.host_str() {
        Some("youtube.com" | "www.youtube.com" | "m.youtube.com" | "youtu.be") => {
            youtube::video_url(input).map(|url| (Provider::YouTube, url))
        }
        Some(
            "twitter.com" | "www.twitter.com" | "mobile.twitter.com" | "x.com" | "www.x.com"
            | "mobile.x.com",
        ) => twitter::video_url(input).map(|url| (Provider::Twitter, url)),
        Some("tiktok.com" | "www.tiktok.com" | "vm.tiktok.com" | "vt.tiktok.com") => {
            tiktok::video_url(input).map(|url| (Provider::TikTok, url))
        }
        _ => Err("Cole um link de vídeo do YouTube, TikTok ou Twitter/X.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{video_url, Provider};

    #[test]
    fn selects_supported_providers_and_rejects_unknown_hosts() {
        assert!(matches!(
            video_url("https://youtu.be/Abcdef_1234"),
            Ok((Provider::YouTube, _))
        ));
        assert!(matches!(
            video_url("https://twitter.com/user/status/123"),
            Ok((Provider::Twitter, _))
        ));
        assert!(matches!(
            video_url("https://vm.tiktok.com/AbC123"),
            Ok((Provider::TikTok, _))
        ));
        assert!(video_url("https://x.com.evil.test/user/status/123").is_err());
        assert!(video_url("https://x.com/user").is_err());
        assert!(video_url("https://tiktok.com.evil.test/@user/video/123").is_err());
    }
}
