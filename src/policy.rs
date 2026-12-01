//! Navigation and back-button policy for the Gemini shell.
//!
//! Kotlin owns the WebView widget. These functions are the decisions Rust
//! makes before that widget is allowed to move.

pub const START_URL: &str = "https://gemini.google.com/";

/// Current reduced Chrome-on-Android user agent, without the WebView `wv` token.
/// Android System WebView appends `wv` by default; Gemini (and Google sign-in)
/// treat that token as an embedded browser. This string is what Chrome Mobile
/// itself sends after the UA-reduction freeze (`Android 10; K`).
pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";

/// `true` means the WebView should go back. `false` means leave the app.
/// Root page (`can_go_back == false`) exits.
pub fn should_go_back(can_go_back: bool) -> bool {
    can_go_back
}

/// Main-frame navigations the shell will load.
///
/// https is allowed so Gemini, Google sign-in, and citation links work.
/// `javascript:`, `intent:`, `file:`, and cleartext `http:` are refused so a
/// page cannot bounce the app into another package or an insecure origin.
pub fn allow_navigation(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("about:blank") || lower.starts_with("blob:") {
        return true;
    }
    if !lower.starts_with("https://") {
        return false;
    }
    host_of(&lower).is_some()
}

/// Host only, for log lines. Never returns the query, so auth codes stay out of logcat.
pub fn host_for_log(url: &str) -> String {
    let lower = url.trim().to_ascii_lowercase();
    host_of(&lower).unwrap_or_else(|| "unknown".to_string())
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() {
        return None;
    }
    let hostport = match authority.rsplit_once('@') {
        Some((_, hostport)) => hostport,
        None => authority,
    };
    let host = if let Some(rest) = hostport.strip_prefix('[') {
        rest.split(']').next()?
    } else {
        hostport.split(':').next()?
    };
    let host = host.trim_matches('.').trim();
    if host.is_empty() || host.contains(char::is_whitespace) {
        None
    } else {
        Some(host.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_exits_only_at_root() {
        assert!(should_go_back(true));
        assert!(!should_go_back(false));
    }

    #[test]
    fn allows_gemini_and_login() {
        assert!(allow_navigation("https://gemini.google.com/"));
        assert!(allow_navigation("https://gemini.google.com/app"));
        assert!(allow_navigation(
            "https://accounts.google.com/ServiceLogin?continue=https://gemini.google.com/"
        ));
        assert!(allow_navigation("https://www.gstatic.com/images/branding/product/2x/gemini_48dp.png"));
    }

    #[test]
    fn allows_internal_schemes() {
        assert!(allow_navigation("about:blank"));
        assert!(allow_navigation("blob:https://gemini.google.com/8c3e"));
    }

    #[test]
    fn blocks_cleartext_and_native_schemes() {
        assert!(!allow_navigation("http://gemini.google.com/"));
        assert!(!allow_navigation("javascript:alert(1)"));
        assert!(!allow_navigation("intent://scan/#Intent;scheme=zxing;end"));
        assert!(!allow_navigation("file:///data/data/com.geminigo.shell/secret"));
        assert!(!allow_navigation("content://media/external/file/1"));
        assert!(!allow_navigation("https://"));
        assert!(!allow_navigation(""));
    }

    #[test]
    fn host_ignores_userinfo_and_port() {
        assert_eq!(
            host_for_log("https://user:pw@evil.example:8443/path?q=1"),
            "evil.example"
        );
        assert_eq!(
            host_for_log("https://gemini.google.com."),
            "gemini.google.com"
        );
    }
}
