use url::Url;

pub fn video_url(input: &str) -> Result<String, String> {
    let url = Url::parse(input).map_err(|_| "Link inválido.")?;
    let id = match (url.host_str(), url.path()) {
        (Some("youtu.be"), path) => Some(path.trim_start_matches('/').to_owned()),
        (Some("youtube.com" | "www.youtube.com" | "m.youtube.com"), path) => match path {
            "/watch" => url.query_pairs().find(|(key, _)| key == "v").map(|(_, id)| id.into_owned()),
            _ => path.strip_prefix("/shorts/").or_else(|| path.strip_prefix("/live/")).map(str::to_owned),
        },
        _ => None,
    };
    let id = id.filter(|id| {
        matches!(url.scheme(), "http" | "https") && id.len() == 11 &&
            id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    }).ok_or("Cole o link de um vídeo do YouTube.")?;
    Ok(format!("https://www.youtube.com/watch?v={id}"))
}
