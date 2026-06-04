use regex::Regex;
use std::sync::LazyLock;

static URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https?://[^\s<>"]+"#).expect("url regex"));

const MEETING_HOSTS: &[&str] = &[
    "zoom.us",
    "zoom.com",
    "teams.microsoft.com",
    "teams.live.com",
    "meet.google.com",
    "webex.com",
    "gotomeeting.com",
    "gotomeet.me",
    "whereby.com",
    "bluejeans.com",
    "chime.aws",
    "slack.com",
    "discord.gg",
];

pub fn extract_conference_url(location: Option<&str>, description: Option<&str>) -> Option<String> {
    let mut candidates = Vec::new();
    for text in [location, description] {
        if let Some(t) = text {
            for cap in URL_RE.captures_iter(t) {
                if let Some(m) = cap.get(0) {
                    candidates.push(m.as_str().trim_end_matches(')').to_string());
                }
            }
        }
    }
    for url in &candidates {
        if is_meeting_url(url) {
            return Some(url.clone());
        }
    }
    candidates.into_iter().next()
}

pub fn is_meeting_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    MEETING_HOSTS.iter().any(|h| lower.contains(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_zoom() {
        let u = extract_conference_url(
            None,
            Some("Join https://us02web.zoom.us/j/123456789"),
        );
        assert!(u.is_some());
    }
}
