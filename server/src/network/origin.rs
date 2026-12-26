//! WebSocket origin validation for local development and configured origins.

/// Accepts non-browser test clients (no Origin header), local development
/// origins, and exact configured production origins.
pub fn is_origin_allowed(origin: Option<&str>, configured: &[String]) -> bool {
    let Some(origin) = origin else {
        return true;
    };
    if origin.is_empty() {
        return true;
    }
    if configured.iter().any(|allowed| allowed == origin) {
        return true;
    }
    is_local_origin(origin)
}

fn is_local_origin(origin: &str) -> bool {
    let Some((scheme, rest)) = origin.split_once("://") else {
        return false;
    };
    if scheme != "http" && scheme != "https" {
        return false;
    }
    let authority = rest.split('/').next().unwrap_or(rest);
    if authority.is_empty() {
        return false;
    }
    let host = if let Some(after_bracket) = authority.strip_prefix('[') {
        // IPv6 literal: [::1] or [::1]:port
        let Some((host, suffix)) = after_bracket.split_once(']') else {
            return false;
        };
        if !suffix.is_empty() && !suffix.starts_with(':') {
            return false;
        }
        host
    } else {
        authority.split(':').next().unwrap_or(authority)
    };
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_non_browser_and_local_origins() {
        assert!(is_origin_allowed(None, &[]));
        assert!(is_origin_allowed(Some(""), &[]));
        for origin in [
            "http://localhost",
            "http://localhost:5173",
            "http://127.0.0.1:8080",
            "https://127.0.0.1",
            "http://[::1]:5173",
        ] {
            assert!(is_origin_allowed(Some(origin), &[]), "{origin}");
        }
    }

    #[test]
    fn rejects_remote_and_malformed_origins() {
        for origin in [
            "https://evil.example",
            "http://localhost.evil.example",
            "ftp://localhost",
            "http://",
            "http://[::1",
            "null",
        ] {
            assert!(!is_origin_allowed(Some(origin), &[]), "{origin}");
        }
        let configured = vec!["https://blaze.pl".to_owned()];
        assert!(is_origin_allowed(Some("https://blaze.pl"), &configured));
        assert!(!is_origin_allowed(
            Some("https://other.example"),
            &configured
        ));
    }
}
