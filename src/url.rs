//! Turning what the user typed into a URL. Pure.

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use url::Url;

/// Everything `encodeURIComponent` escapes.
const QUERY: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// The host name part of scheme-less input, lower-cased, without userinfo or port.
fn host_name(text: &str) -> String {
    let host = text.split(['/', '?', '#']).next().unwrap_or("");
    let host = match host.rsplit_once(':') {
        Some((h, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => h,
        _ => host,
    };
    // Userinfo may not contain ":" here: "mailto:a@b.com" is not a host.
    let host = match host.split_once('@') {
        Some((user, h)) if !user.contains(':') => h,
        _ => host,
    };
    host.to_lowercase()
}

fn is_ipv4(name: &str) -> bool {
    let mut parts = 0;
    name.split('.').all(|p| {
        parts += 1;
        (1..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit())
    }) && parts == 4
}

fn is_ipv6(name: &str) -> bool {
    name.strip_prefix('[')
        .and_then(|n| n.strip_suffix(']'))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_hexdigit() || b == b':'))
}

/// Dotted labels ending in a top-level name. Unicode letters count, so that
/// international names ("blåbær.no") are hosts too.
fn is_domain(name: &str) -> bool {
    let mut labels = 0;
    let mut last = "";
    let ok = name.split('.').all(|label| {
        labels += 1;
        last = label;
        !label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '-')
    });
    ok && labels >= 2 && last.chars().count() >= 2 && last.chars().next().is_some_and(char::is_alphabetic)
}

fn has_scheme(text: &str) -> bool {
    let Some((scheme, _)) = text.split_once(':') else { return false };
    scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
}

/// As typed when plain ASCII; otherwise the parsed form, so the web view never
/// sees a raw international host name.
fn as_typed(text: &str, parsed: &Url) -> String {
    if text.is_ascii() {
        text.to_string()
    } else {
        parsed.to_string()
    }
}

/// Resolve address-bar input to a URL: a URL as typed, a bare host, or a search.
pub fn resolve_input(input: &str, search: &str) -> String {
    let text = input.trim();
    if text.is_empty() {
        return "about:blank".into();
    }
    if !text.contains(char::is_whitespace) {
        // "localhost:3000" parses as a scheme, so test for a host first.
        let name = host_name(text);
        // Names under .localhost always mean this machine (RFC 6761).
        let local = name == "localhost" || name.ends_with(".localhost") || is_ipv4(&name) || is_ipv6(&name);
        if local || is_domain(&name) {
            let candidate = format!("{}{text}", if local { "http://" } else { "https://" });
            if let Ok(parsed) = Url::parse(&candidate) {
                return as_typed(&candidate, &parsed);
            }
        }
        if let Some(parsed) = navigable(text).filter(|_| has_scheme(text)) {
            return as_typed(text, &parsed);
        }
    }
    search_url(text, search)
}

/// The search URL for a query: `%s` in the template is replaced, or the query
/// is appended when there is none. Always a search, never an address.
pub fn search_url(query: &str, search: &str) -> String {
    let encoded = utf8_percent_encode(query.trim(), QUERY).to_string();
    match search.split_once("%s") {
        Some((before, after)) => format!("{before}{encoded}{after}"),
        None => format!("{search}{encoded}"),
    }
}

/// Whether the browser may load this URL in a tab. Blocks javascript: and friends.
pub fn is_navigable(url: &str) -> bool {
    navigable(url).is_some()
}

fn navigable(url: &str) -> Option<Url> {
    Url::parse(url).ok().filter(|u| matches!(u.scheme(), "http" | "https" | "file" | "about" | "data" | "blob"))
}

/// Whether a URL coming from web content (pop-up, link) may open in a tab.
pub fn is_web_url(url: &str) -> bool {
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    (lower.starts_with("http://") || lower.starts_with("https://"))
        && Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host())
}

/// Short form for the bar: host plus path, without scheme or "www.".
pub fn display_url(url: &str) -> String {
    if url.is_empty() || url == "about:blank" {
        return String::new();
    }
    let Ok(u) = Url::parse(url) else { return url.to_string() };
    let (true, Some(host)) = (matches!(u.scheme(), "http" | "https"), u.host_str()) else {
        return url.to_string();
    };
    let mut out = host.strip_prefix("www.").unwrap_or(host).to_string();
    if let Some(port) = u.port() {
        out.push_str(&format!(":{port}"));
    }
    let query = u.query().filter(|q| !q.is_empty());
    let fragment = u.fragment().filter(|f| !f.is_empty());
    if u.path() != "/" || query.is_some() || fragment.is_some() {
        out.push_str(u.path());
        if let Some(q) = query {
            out.push('?');
            out.push_str(q);
        }
        if let Some(f) = fragment {
            out.push('#');
            out.push_str(f);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: &str = "https://duckduckgo.com/?q=%s";

    fn r(input: &str) -> String {
        resolve_input(input, S)
    }

    fn search_for(q: &str) -> String {
        format!("https://duckduckgo.com/?q={}", utf8_percent_encode(q, QUERY))
    }

    #[test]
    fn bare_domains_get_https() {
        assert_eq!(r("example.com"), "https://example.com");
        assert_eq!(r("sub.example.co.uk/path?x=1#y"), "https://sub.example.co.uk/path?x=1#y");
        assert_eq!(r("example.com:8443/a"), "https://example.com:8443/a");
        assert_eq!(r("Example.COM"), "https://Example.COM");
        assert_eq!(r("  example.com \n"), "https://example.com");
        assert_eq!(r("user@example.com"), "https://user@example.com");
    }

    #[test]
    fn local_addresses_get_http() {
        assert_eq!(r("localhost"), "http://localhost");
        assert_eq!(r("localhost:3000"), "http://localhost:3000");
        assert_eq!(r("app.localhost:3000/x"), "http://app.localhost:3000/x");
        assert_eq!(r("notlocalhost.com"), "https://notlocalhost.com");
        assert_eq!(r("localhost:3000/a/b?c=d"), "http://localhost:3000/a/b?c=d");
        assert_eq!(r("127.0.0.1:8080/x"), "http://127.0.0.1:8080/x");
        assert_eq!(r("192.168.1.1"), "http://192.168.1.1");
        assert_eq!(r("[::1]:3000"), "http://[::1]:3000");
        assert_eq!(r("LOCALHOST:3000"), "http://LOCALHOST:3000");
        assert_eq!(r("user@localhost:3000"), "http://user@localhost:3000");
    }

    #[test]
    fn international_domains_are_hosts_in_ascii_form() {
        let out = r("blåbær.no");
        assert!(out.starts_with("https://xn--") && out.ends_with(".no/"), "{out}");
        assert!(out.is_ascii());
        let out = r("bücher.de/katalog");
        assert!(out.starts_with("https://xn--") && out.ends_with(".de/katalog"), "{out}");
    }

    #[test]
    fn explicit_urls_are_unchanged() {
        for url in [
            "https://a.b/c",
            "http://localhost:3000/",
            "HTTPS://EXAMPLE.COM/A",
            "https://example.com/?q=a%20b#frag",
            "file:///tmp/x.html",
            "about:blank",
            "data:text/plain,hi",
        ] {
            assert_eq!(r(url), url);
        }
    }

    #[test]
    fn empty_input_is_a_blank_page() {
        assert_eq!(r(""), "about:blank");
        assert_eq!(r("   \t\n"), "about:blank");
    }

    #[test]
    fn phrases_words_and_non_hosts_are_searches() {
        assert_eq!(r("hello world"), "https://duckduckgo.com/?q=hello%20world");
        assert_eq!(r("what is rust?"), "https://duckduckgo.com/?q=what%20is%20rust%3F");
        for q in ["rust", "foo.bar baz", "3.14", "1.2.3", ".com", "a..b", "c++", "?", "example.c", "a.b.", "-", "."] {
            assert_eq!(r(q), search_for(q), "{q}");
        }
    }

    #[test]
    fn the_query_is_url_encoded() {
        assert_eq!(r("a&b=c #d"), "https://duckduckgo.com/?q=a%26b%3Dc%20%23d");
        assert_eq!(r("cost $& $1 $$"), "https://duckduckgo.com/?q=cost%20%24%26%20%241%20%24%24");
        assert_eq!(r("100% %s"), "https://duckduckgo.com/?q=100%25%20%25s");
        assert_eq!(r("blåbær syltetøy"), "https://duckduckgo.com/?q=bl%C3%A5b%C3%A6r%20syltet%C3%B8y");
        assert_eq!(r("it's (a) test!*~"), "https://duckduckgo.com/?q=it's%20(a)%20test!*~");
    }

    #[test]
    fn search_templates() {
        assert_eq!(resolve_input("hello world", "https://s.example/?q="), "https://s.example/?q=hello%20world");
        assert_eq!(resolve_input("a b", "https://s.example/search?q=%s&ia=web"), "https://s.example/search?q=a%20b&ia=web");
        // Only the first %s is the placeholder.
        assert_eq!(search_url("x", "https://s.example/%s/%s"), "https://s.example/x/%s");
        assert_eq!(search_url("x", ""), "x");
    }

    #[test]
    fn search_url_never_treats_the_query_as_an_address() {
        assert_eq!(search_url("example.com", S), "https://duckduckgo.com/?q=example.com");
        assert_eq!(search_url("https://a.b/c", S), "https://duckduckgo.com/?q=https%3A%2F%2Fa.b%2Fc");
        assert_eq!(search_url("  padded  ", S), "https://duckduckgo.com/?q=padded");
        assert_eq!(search_url("", S), "https://duckduckgo.com/?q=");
    }

    #[test]
    fn unknown_and_dropped_schemes_are_searched() {
        for q in ["chrome://settings", "foo:bar", "mailto:someone@example.com", "view-source:https://x.y", "user:pass@example.com"] {
            assert_eq!(r(q), search_for(q), "{q}");
        }
    }

    #[test]
    fn never_returns_a_script_url() {
        for input in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            " javascript:alert(1) ",
            "javascript://example.com/%0aalert(1)",
            "javascript:alert(1)//example.com",
            "javascript:alert(1)@example.com",
            "javascript:void(0)",
            "java\tscript:alert(1)",
            "vbscript:msgbox(1)",
            "javascript:example.com",
            "x@javascript:alert(1)",
            "javascript:x@example.com",
        ] {
            let out = r(input);
            assert_eq!(out, search_for(input.trim()), "{input:?}");
            assert!(is_web_url(&out));
        }
    }

    #[test]
    fn hosts_the_url_parser_rejects_are_searched() {
        for q in ["999.999.999.999", "localhost:99999999", "[::zz]", "[:::::::::]"] {
            assert_eq!(r(q), search_for(q), "{q}");
        }
    }

    #[test]
    fn odd_input_never_panics_and_is_always_loadable() {
        let long = "a".repeat(5000);
        let inputs = [
            "@", ":", "://", "http://", "https:", "[", "[::1", "]", "%", "%E0%A4%A", "\u{0}", "\u{fffd}", "🙂", "🙂.🙂",
            "é́.é́", "constructor", "__proto__", "localhost:", "a@b@c.com", "@example.com", "ex ample.com", ".", "..",
            "-.-", "a.b:c", "\u{202e}moc.elpmaxe", "１２７.０.０.１", long.as_str(),
        ];
        for input in inputs {
            let out = r(input);
            assert!(!out.is_empty());
            assert!(is_navigable(&out), "{input:?} -> {out}");
            assert!(!out.to_lowercase().starts_with("javascript:"));
            let _ = display_url(input);
            let _ = display_url(&out);
            let _ = is_web_url(input);
        }
    }

    #[test]
    fn navigable() {
        for u in ["https://a.b/c", "http://localhost:3000", "file:///x", "about:blank", "data:text/plain,x", "blob:https://a.b/id"] {
            assert!(is_navigable(u), "{u}");
        }
        for u in [
            "javascript:alert(1)",
            "JAVASCRIPT:alert(1)",
            " javascript:alert(1)",
            "\tjavascript:alert(1)",
            "java\nscript:alert(1)",
            "vbscript:x",
            "view-source:https://x.y",
            "view-source:javascript:alert(1)",
            "chrome://settings",
            "mailto:a@b.c",
            "ftp://a.b",
            "",
            " ",
            "example.com",
            "hello world",
            "://",
            "http://",
        ] {
            assert!(!is_navigable(u), "{u:?}");
        }
    }

    #[test]
    fn web_urls() {
        for u in ["https://a.b/c", "http://localhost:3000", "HTTPS://A.B", "http://[::1]/"] {
            assert!(is_web_url(u), "{u}");
        }
        for u in [
            "file:///x",
            "about:blank",
            "data:text/html,x",
            "blob:https://a.b/id",
            "javascript:alert(1)",
            "http:a.b",
            "https:/a.b",
            " https://a.b",
            "http://",
            "",
            "htt",
            "ééééhttp://a.b",
        ] {
            assert!(!is_web_url(u), "{u:?}");
        }
    }

    #[test]
    fn display() {
        assert_eq!(display_url("https://www.example.com/"), "example.com");
        assert_eq!(display_url("https://example.com"), "example.com");
        assert_eq!(display_url("http://www.example.com/a/b"), "example.com/a/b");
        assert_eq!(display_url("https://example.com/a?b=1&c=2#d"), "example.com/a?b=1&c=2#d");
        assert_eq!(display_url("https://example.com/?q=x"), "example.com/?q=x");
        assert_eq!(display_url("https://example.com/#top"), "example.com/#top");
        assert_eq!(display_url("https://example.com/?"), "example.com");
        assert_eq!(display_url("http://localhost:3000/"), "localhost:3000");
        assert_eq!(display_url("http://localhost:3000/x"), "localhost:3000/x");
        assert_eq!(display_url("http://[::1]:8080/x"), "[::1]:8080/x");
        // Only a leading www. label goes.
        assert_eq!(display_url("https://wwwx.example.com/"), "wwwx.example.com");
        assert_eq!(display_url("https://a.www.example.com/"), "a.www.example.com");
        assert_eq!(display_url("https://example.com/www."), "example.com/www.");
        assert_eq!(display_url("about:blank"), "");
        assert_eq!(display_url(""), "");
        assert_eq!(display_url("file:///tmp/x.html"), "file:///tmp/x.html");
        assert_eq!(display_url("not a url"), "not a url");
        // Credentials are not shown.
        assert_eq!(display_url("https://user:secret@example.com/a"), "example.com/a");
    }
}
