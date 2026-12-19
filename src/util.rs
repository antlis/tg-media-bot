//! Pure helpers: URL handling, formatting, sanitizing.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Replace absolute filesystem paths in an error message with `<path>`.
/// http(s) URLs are kept intact so user-facing diagnostics stay useful.
pub fn redact_paths(s: &str) -> String {
    fn boundary(c: char) -> bool {
        c.is_whitespace() || matches!(c, '"' | '\'' | '(' | '[' | '{' | '=' | ',' | ';')
    }
    fn path_end(s: &str, quote: Option<char>) -> usize {
        if let Some(q) = quote {
            return s.find(q).unwrap_or(s.len());
        }
        for (i, c) in s.char_indices() {
            if c.is_whitespace()
                || matches!(c, '"' | '\'' | '`' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';')
                || (c == ':' && s[i + c.len_utf8()..].chars().next().is_none_or(char::is_whitespace))
            {
                return i;
            }
        }
        s.len()
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while !rest.is_empty() {
        if rest.starts_with("http://") || rest.starts_with("https://") {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        if let Some(after) = rest.strip_prefix("file://") {
            let quote = out.chars().last().filter(|c| matches!(c, '"' | '\''));
            out.push_str("file://");
            rest = after;
            if rest.starts_with('/') {
                let end = path_end(rest, quote);
                if end > 1 {
                    out.push_str("<path>");
                    rest = &rest[end..];
                    continue;
                }
            }
            continue;
        }
        let ch = rest.chars().next().unwrap();
        if ch == '/' {
            let prev = out.chars().last();
            if prev.is_none() || prev.is_some_and(boundary) {
                let quote = prev.filter(|c| matches!(c, '"' | '\''));
                let end = path_end(rest, quote);
                if end > 1 {
                    out.push_str("<path>");
                    rest = &rest[end..];
                    continue;
                }
            }
        }
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    out
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// Pull up to `max` distinct http(s) URLs out of free text.
pub fn extract_urls(text: &str, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // ASCII lowercasing keeps byte offsets identical to `text`.
    let lower = text.to_ascii_lowercase();
    let mut pos = 0;
    while pos < text.len() && out.len() < max {
        let rest = &lower[pos..];
        let start = match (rest.find("http://"), rest.find("https://")) {
            (Some(a), Some(b)) => a.min(b),
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => break,
        };
        let s = &text[pos + start..];
        let end = s
            .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '[' | ']' | '{' | '}' | '"' | '|' | '`'))
            .unwrap_or(s.len());
        let mut url = s[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', '\'']);
        if url.ends_with(')') && !url.contains('(') {
            url = url.trim_end_matches(')');
        }
        if is_valid_url(url) && !out.iter().any(|u| u == url) {
            out.push(url.to_string());
        }
        pos += start + end.max(1);
    }
    out
}

pub fn is_valid_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let rest = match lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://")) {
        Some(r) => r,
        None => return false,
    };
    url.len() <= 2048 && !rest.is_empty() && !rest.starts_with('/') && host_of(url).is_some()
}

/// Lowercased host of an http(s) URL, without userinfo and port.
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let hostport = authority.rsplit('@').next()?;
    let host =
        if let Some(v6) = hostport.strip_prefix('[') { v6.split(']').next()? } else { hostport.split(':').next()? };
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

pub const DEFAULT_ALLOWED_DOMAINS: &[&str] = &[
    "youtube.com",
    "youtu.be",
    "youtube-nocookie.com",
    "music.youtube.com",
    "x.com",
    "twitter.com",
    "vxtwitter.com",
    "fxtwitter.com",
    "instagram.com",
    "tiktok.com",
    "vm.tiktok.com",
    "soundcloud.com",
    "rutube.ru",
    "vimeo.com",
    "reddit.com",
    "redd.it",
    "twitch.tv",
    "clips.twitch.tv",
    "dailymotion.com",
    "facebook.com",
    "fb.watch",
    "t.me",
    "telegram.me",
    "bandcamp.com",
    "bilibili.com",
    "b23.tv",
    "vk.com",
    "vk.ru",
    "vkvideo.ru",
    "spotify.com",
];

pub fn default_allowed_domains() -> Vec<String> {
    DEFAULT_ALLOWED_DOMAINS.iter().map(|s| (*s).to_string()).collect()
}

/// True when `url` host is on the allowlist (or the list is empty = allow all).
/// Matches exact host or any subdomain.
pub fn url_allowed(url: &str, allowed: &[String]) -> bool {
    if allowed.is_empty() {
        return true;
    }
    let Some(host) = host_of(url) else {
        return false;
    };
    allowed.iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

/// True if the URL points at this machine or a private network. Stops users
/// from making the bot fetch internal services (SSRF) and post the result.
pub fn is_private_url(url: &str) -> bool {
    match host_of(url) {
        Some(h) => is_private_host(&h),
        None => true,
    }
}

fn is_private_host(host: &str) -> bool {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => is_private_v4(v4),
            IpAddr::V6(v6) => is_private_v6(v6),
        };
    }
    // Single-label names ("localhost", docker service names) and odd numeric
    // spellings of IPs (0x7f.1, 2130706433) that resolvers still accept.
    if !host.contains('.') {
        return true;
    }
    if host.chars().all(|c| c.is_ascii_hexdigit() || c == '.' || c == 'x') {
        return true;
    }
    [".localhost", ".local", ".internal", ".lan", ".home", ".intranet"].iter().any(|s| host.ends_with(s))
}

fn is_private_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || o[0] == 0
        || (o[0] == 100 && (64..128).contains(&o[1])) // CGNAT
        || o[0] >= 224 // multicast + reserved
}

fn is_private_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_private_v4(v4);
    }
    let seg = ip.segments();
    ip.is_loopback()
        || ip.is_unspecified()
        || (seg[0] & 0xfe00) == 0xfc00 // unique local
        || (seg[0] & 0xffc0) == 0xfe80 // link local
        || (seg[0] & 0xff00) == 0xff00 // multicast
}

/// Canonical form used only as a cache key: fragment and tracking params dropped.
pub fn normalize_url(url: &str) -> String {
    let no_frag = url.split('#').next().unwrap_or(url);
    let Some((base, query)) = no_frag.split_once('?') else {
        return no_frag.to_string();
    };
    const TRACKING: [&str; 18] = [
        "si",
        "feature",
        "igsh",
        "igshid",
        "fbclid",
        "gclid",
        "ref_src",
        "ref_url",
        "pp",
        "ysclid",
        "dnt",
        "origin",
        "source",
        "context",
        "sender_device",
        "is_from_webapp",
        "t",
        "time_continue",
    ];
    let kept: Vec<&str> = query
        .split('&')
        .filter(|p| {
            let key = p.split('=').next().unwrap_or("");
            !p.is_empty() && !key.starts_with("utm_") && !TRACKING.contains(&key)
        })
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

pub fn fmt_size(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else if mb >= 10.0 {
        format!("{mb:.0} MB")
    } else {
        format!("{mb:.1} MB")
    }
}

pub fn fmt_duration(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs % 3600 / 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn progress_bar(pct: f32) -> String {
    const WIDTH: usize = 10;
    let filled = ((pct.clamp(0.0, 100.0) / 100.0) * WIDTH as f32) as usize;
    let mut s = String::with_capacity(WIDTH * 3);
    for i in 0..WIDTH {
        s.push(if i < filled { '▰' } else { '▱' });
    }
    s
}

/// Cut a string to at most `max` chars (not bytes) on a char boundary.
pub fn truncate_chars(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}

/// Filesystem- and Telegram-safe file stem, capped at `max_bytes`.
/// Drop generic or machine-generated attachment names so UI/captions show nothing
/// instead of noise like "Photo" or "8co28-1649586093128581120".
pub fn meaningful_title(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let low = t.to_ascii_lowercase();
    if matches!(
        low.as_str(),
        "photo"
            | "image"
            | "img"
            | "picture"
            | "gif"
            | "animation"
            | "video"
            | "audio"
            | "document"
            | "file"
            | "media"
            | "telegram media"
            | "telegram photo"
            | "untitled"
            | "unknown"
    ) {
        return None;
    }
    let token_only = t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
    let has_whitespace = t.chars().any(char::is_whitespace);
    let has_digit = t.chars().any(|c| c.is_ascii_digit());
    let longest_digits = t.split(|c: char| !c.is_ascii_digit()).map(str::len).max().unwrap_or(0);
    if token_only && (longest_digits >= 10 || (!has_whitespace && t.len() >= 14 && has_digit)) {
        return None;
    }
    Some(t.to_string())
}

pub fn sanitize_filename(name: &str, max_bytes: usize) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_space = false;
    for c in name.chars() {
        let c =
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { ' ' } else { c };
        if c.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
            }
            last_space = true;
        } else {
            out.push(c);
            last_space = false;
        }
    }
    let mut cut = out.len().min(max_bytes);
    while !out.is_char_boundary(cut) {
        cut -= 1;
    }
    out.truncate(cut);
    let out = out.trim_matches([' ', '.']).to_string();
    if out.is_empty() {
        "media".to_string()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_urls() {
        let urls = extract_urls("look: https://youtu.be/abc?x=1, and HTTP://Example.com/a.", 3);
        assert_eq!(urls, vec!["https://youtu.be/abc?x=1", "HTTP://Example.com/a"]);
        assert!(extract_urls("no links here http:// https://", 3).is_empty());
        assert_eq!(extract_urls("https://a.com https://a.com https://b.com https://c.com", 2).len(), 2);
        assert_eq!(extract_urls("(https://a.com/x)", 3), vec!["https://a.com/x"]);
        assert_eq!(extract_urls("https://en.wikipedia.org/wiki/A_(b)", 3), vec!["https://en.wikipedia.org/wiki/A_(b)"]);
    }

    #[test]
    fn hosts() {
        assert_eq!(host_of("https://user:pw@WWW.Example.com:8080/p?q#f").as_deref(), Some("www.example.com"));
        assert_eq!(host_of("http://[::1]:80/x").as_deref(), Some("::1"));
    }

    #[test]
    fn private_urls() {
        for u in [
            "http://localhost/x",
            "http://127.0.0.1:8081/",
            "http://10.1.2.3/",
            "http://192.168.0.1/",
            "http://169.254.169.254/latest/meta-data",
            "http://[::1]/",
            "http://[fd00::1]/",
            "http://telegram-bot-api:8081/",
            "http://2130706433/",
            "http://0x7f.0.0.1/",
            "http://router.lan/",
            "http://[::ffff:10.0.0.1]/",
        ] {
            assert!(is_private_url(u), "{u} should be private");
        }
        for u in ["https://youtube.com/watch?v=1", "https://8.8.8.8/x", "https://cdn.example.org/a.mp4"] {
            assert!(!is_private_url(u), "{u} should be public");
        }
    }

    #[test]
    fn normalizes() {
        assert_eq!(normalize_url("https://youtu.be/abc?si=xyz#t=1"), "https://youtu.be/abc");
        assert_eq!(normalize_url("https://a.com/w?v=1&utm_source=x&feature=share"), "https://a.com/w?v=1");
        assert_eq!(normalize_url("https://a.com/w"), "https://a.com/w");
    }

    #[test]
    fn formatting() {
        assert_eq!(fmt_size(5 * 1_048_576 + 524_288), "5.5 MB");
        assert_eq!(fmt_size(150 * 1_048_576), "150 MB");
        assert_eq!(fmt_size(1536 * 1_048_576), "1.50 GB");
        assert_eq!(fmt_duration(59), "0:59");
        assert_eq!(fmt_duration(3723), "1:02:03");
        assert_eq!(progress_bar(0.0), "▱▱▱▱▱▱▱▱▱▱");
        assert_eq!(progress_bar(55.0), "▰▰▰▰▰▱▱▱▱▱");
        assert_eq!(progress_bar(250.0), "▰▰▰▰▰▰▰▰▰▰");
    }

    #[test]
    fn filters_unhelpful_titles() {
        assert_eq!(meaningful_title("  "), None);
        assert_eq!(meaningful_title("Photo"), None);
        assert_eq!(meaningful_title("Telegram media"), None);
        assert_eq!(meaningful_title("8co28-1649586093128581120"), None);
        assert_eq!(meaningful_title("1649586093128581120"), None);
        assert_eq!(meaningful_title("Black Cat"), Some("Black Cat".into()));
        assert_eq!(meaningful_title("mredrollo - Follower"), Some("mredrollo - Follower".into()));
        assert_eq!(meaningful_title("Track01"), Some("Track01".into()));
    }

    #[test]
    fn sanitizes() {
        assert_eq!(sanitize_filename("a/b\\c: d?  e", 100), "a b c d e");
        assert_eq!(sanitize_filename("...", 100), "media");
        assert_eq!(sanitize_filename("Привет мир", 9), "Прив");
        assert_eq!(truncate_chars("Привет", 3), "При");
    }

    #[test]
    fn allowed_domains() {
        let allowed: Vec<String> = vec!["youtube.com".into(), "youtu.be".into()];
        assert!(url_allowed("https://www.youtube.com/watch?v=1", &allowed));
        assert!(url_allowed("https://music.youtube.com/watch?v=1", &allowed));
        assert!(url_allowed("https://youtu.be/abc", &allowed));
        assert!(!url_allowed("https://example.com/watch?v=1", &allowed));
        assert!(!url_allowed("https://notyoutube.com/x", &allowed));
        assert!(url_allowed("https://anything.example", &[])); // empty = allow all
        let defaults = default_allowed_domains();
        assert!(url_allowed("https://vk.ru/audio1_2", &defaults));
        assert!(url_allowed("https://open.spotify.com/track/abc", &defaults));
    }
    #[test]
    fn redacts_server_paths() {
        assert_eq!(
            redact_paths("file \"/home/lad/telegram-bot-api-data/bot-tmp/job-1/Black Cat.mp4\" can't be opened"),
            "file \"<path>\" can't be opened"
        );
        assert_eq!(
            redact_paths("could not read /var/lib/telegram-bot-api/123:abc/videos/file_0.mp4: No such file"),
            "could not read <path>: No such file"
        );
        assert_eq!(redact_paths("open file:///home/lad/foo.mp4 failed"), "open file://<path> failed");
        assert_eq!(redact_paths("see https://example.com/a/b?x=/home/u"), "see https://example.com/a/b?x=/home/u");
        assert_eq!(redact_paths("see /"), "see /");
    }
}
