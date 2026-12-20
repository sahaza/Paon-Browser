//! Platform dispatch for the browser chrome.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(target_os = "windows")]
pub use windows::*;

pub const HOMEPAGE: &str = "https://lite.duckduckgo.com/lite/";

/// Normalize address-bar input: add https:// to bare domains, otherwise search.
pub fn normalize_url(input: &str) -> String {
    let t = input.trim();
    if t.is_empty() {
        return HOMEPAGE.to_string();
    }
    if t.starts_with("https://")
        || t.starts_with("http://")
        || t.starts_with("about:")
        || t.starts_with("file://")
    {
        return t.to_string();
    }
    if looks_like_url(t) {
        format!("https://{}", t)
    } else {
        format!("https://lite.duckduckgo.com/lite/?q={}", url_encode(t))
    }
}

fn looks_like_url(s: &str) -> bool {
    if s.contains(char::is_whitespace) {
        return false;
    }
    let host = s.split('/').next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    match host.rsplit('.').next() {
        Some(tld) => host.contains('.') && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()),
        None => false,
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
