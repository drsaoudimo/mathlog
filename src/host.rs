// Host facilities used by Mathlog programs which need an operating system.
//
// The browser engine itself is written in Mathlog. This module is the small
// runtime boundary between that engine and Linux: sockets, files, arguments,
// stdin and TLS transport. It deliberately has no third-party dependencies.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const ML_MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
const ML_MAX_REDIRECTS: usize = 5;

#[derive(Clone, Default)]
pub struct MlHostState {
    pub status: i64,
    pub content_type: String,
    pub final_url: String,
    pub error: String,
    pub file_error: String,
    pub headers: Vec<(String, String)>,
    // In-memory browser facade used by the interpreter and native tests.  The
    // JavaScript backend replaces these functions with real DOM/state calls.
    pub dom_html: String,
    pub dom_inner_html: Vec<(String, String)>,
    pub dom_text: Vec<(String, String)>,
    pub dom_values: Vec<(String, String)>,
    pub js_state: Vec<(String, String)>,
    pub alerts: Vec<String>,
}

static ML_HOST_STATE: OnceLock<Mutex<MlHostState>> = OnceLock::new();

fn ml_state() -> &'static Mutex<MlHostState> {
    ML_HOST_STATE.get_or_init(|| Mutex::new(MlHostState::default()))
}

fn ml_lock_state() -> std::sync::MutexGuard<'static, MlHostState> {
    ml_state().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Clone)]
struct MlResponse {
    body: String,
    status: i64,
    content_type: String,
    final_url: String,
    headers: Vec<(String, String)>,
}

fn ml_store_response(response: &MlResponse) {
    let mut state = ml_lock_state();
    state.status = response.status;
    state.content_type = response.content_type.clone();
    state.final_url = response.final_url.clone();
    state.error.clear();
    state.headers = response.headers.clone();
}

fn ml_store_error(url: &str, error: String) {
    let mut state = ml_lock_state();
    state.status = 0;
    state.content_type.clear();
    state.final_url = url.to_string();
    state.error = error;
    state.headers.clear();
}

/// Fetch a URL and return its body.  Transport errors are reported by
/// `http_error()` rather than panicking the Mathlog program.
pub fn ml_http_get(url: &str) -> String {
    match ml_fetch(url, 0) {
        Ok(response) => {
            ml_store_response(&response);
            response.body
        }
        Err(error) => {
            ml_store_error(url, error);
            String::new()
        }
    }
}

pub fn ml_http_status() -> i64 {
    ml_lock_state().status
}

pub fn ml_http_content_type() -> String {
    ml_lock_state().content_type.clone()
}

pub fn ml_http_final_url() -> String {
    ml_lock_state().final_url.clone()
}

pub fn ml_http_error() -> String {
    ml_lock_state().error.clone()
}

pub fn ml_http_header(name: &str) -> String {
    let state = ml_lock_state();
    let wanted = name.to_ascii_lowercase();
    state
        .headers
        .iter()
        .find(|(key, _)| key.to_ascii_lowercase() == wanted)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

pub fn ml_file_read(path: &str) -> String {
    let mut state = ml_lock_state();
    state.file_error.clear();
    drop(state);
    match std::fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            ml_lock_state().file_error = error.to_string();
            String::new()
        }
    }
}

pub fn ml_file_write(path: &str, contents: &str) -> i64 {
    match std::fs::write(path, contents.as_bytes()) {
        Ok(()) => {
            ml_lock_state().file_error.clear();
            0
        }
        Err(error) => {
            ml_lock_state().file_error = error.to_string();
            -1
        }
    }
}

pub fn ml_file_error() -> String {
    ml_lock_state().file_error.clone()
}

/// Number of user arguments, excluding the executable name.
pub fn ml_args_count() -> i64 {
    std::env::args().count().saturating_sub(1) as i64
}

/// Zero-based user argument; the executable name is not exposed.
pub fn ml_arg_at(index: i64) -> String {
    if index < 0 {
        return String::new();
    }
    std::env::args()
        .nth(index as usize + 1)
        .unwrap_or_default()
}

pub fn ml_read_line() -> String {
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) => String::new(),
        Ok(_) => {
            while line.ends_with('\n') || line.ends_with('\r') {
                line.pop();
            }
            line
        }
        Err(error) => {
            ml_lock_state().file_error = error.to_string();
            String::new()
        }
    }
}

pub fn ml_eprint(text: &str) -> i64 {
    eprint!("{text}");
    0
}

pub fn ml_getenv(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Browser facade.  These are deliberately small runtime operations; HTML and
// JavaScript interpretation remain in Mathlog.  Native tests can inspect the
// same in-memory state without requiring a graphical display.
// ---------------------------------------------------------------------------

pub fn ml_dom_set_html(html: &str) -> i64 {
    ml_lock_state().dom_html = html.to_string();
    0
}

pub fn ml_dom_set_inner_html(id: &str, html: &str) -> i64 {
    let mut state = ml_lock_state();
    if id == "page" {
        state.dom_html = html.to_string();
    }
    if let Some((_, current)) = state
        .dom_inner_html
        .iter_mut()
        .find(|(element, _)| element == id)
    {
        *current = html.to_string();
    } else {
        state.dom_inner_html.push((id.to_string(), html.to_string()));
    }
    0
}

pub fn ml_dom_set_text(id: &str, text: &str) -> i64 {
    let mut state = ml_lock_state();
    if let Some((_, current)) = state
        .dom_text
        .iter_mut()
        .find(|(element, _)| element == id)
    {
        *current = text.to_string();
    } else {
        state.dom_text.push((id.to_string(), text.to_string()));
    }
    0
}

pub fn ml_dom_get_text(id: &str) -> String {
    ml_lock_state()
        .dom_text
        .iter()
        .find(|(element, _)| element == id)
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
}

pub fn ml_dom_set_value(id: &str, value: &str) -> i64 {
    let mut state = ml_lock_state();
    if let Some((_, current)) = state
        .dom_values
        .iter_mut()
        .find(|(element, _)| element == id)
    {
        *current = value.to_string();
    } else {
        state.dom_values.push((id.to_string(), value.to_string()));
    }
    0
}

pub fn ml_dom_get_value(id: &str) -> String {
    ml_lock_state()
        .dom_values
        .iter()
        .find(|(element, _)| element == id)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

pub fn ml_dom_alert(text: &str) -> i64 {
    ml_lock_state().alerts.push(text.to_string());
    0
}

pub fn ml_js_state_get(key: &str) -> String {
    ml_lock_state()
        .js_state
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

pub fn ml_js_state_set(key: &str, value: &str) -> i64 {
    let mut state = ml_lock_state();
    if let Some((_, current)) = state.js_state.iter_mut().find(|(name, _)| name == key) {
        *current = value.to_string();
    } else {
        state.js_state.push((key.to_string(), value.to_string()));
    }
    0
}

// ---------------------------------------------------------------------------
// String primitives.  Keeping these in the host runtime makes parsing large
// HTML documents linear instead of repeatedly scanning with char_at().
// ---------------------------------------------------------------------------

pub fn ml_str_find(haystack: &str, needle: &str) -> i64 {
    match haystack.find(needle) {
        Some(byte) => haystack[..byte].chars().count() as i64,
        None => -1,
    }
}

pub fn ml_array_push(mut values: Vec<String>, value: String) -> Vec<String> {
    values.push(value);
    values
}

pub fn ml_array_join(values: &[String], separator: &str) -> String {
    values.join(separator)
}

pub fn ml_format_i64(value: i64) -> String {
    value.to_string()
}

/// Parse a JavaScript-like numeric literal for the small Mathlog JS runtime.
/// Invalid input is represented by NaN so the Mathlog evaluator can report it.
pub fn ml_str_to_f64(text: &str) -> f64 {
    match text.trim() {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        "NaN" => f64::NAN,
        other => other.parse::<f64>().unwrap_or(f64::NAN),
    }
}

pub fn ml_format_f64(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value == f64::INFINITY {
        return "Infinity".to_string();
    }
    if value == f64::NEG_INFINITY {
        return "-Infinity".to_string();
    }
    value.to_string()
}

pub fn ml_str_byte_len(text: &str) -> i64 {
    text.len() as i64
}

/// Byte-oriented search used by tokenizers.  Unlike `ml_str_find`, the start
/// and result are byte offsets, so ASCII delimiters can be scanned without
/// repeatedly walking Unicode characters.
pub fn ml_str_find_byte(text: &str, needle: &str, start: i64) -> i64 {
    if start < 0 || start as usize > text.len() {
        return -1;
    }
    let start = start as usize;
    match text.get(start..) {
        Some(remaining) => match remaining.find(needle) {
            Some(index) => (start + index) as i64,
            None => -1,
        },
        None => -1,
    }
}

pub fn ml_str_slice_bytes(text: &str, start: i64, end: i64) -> String {
    if start < 0 || end < start {
        return String::new();
    }
    text.get(start as usize..end as usize)
        .unwrap_or("")
        .to_string()
}

pub fn ml_str_lower(text: &str) -> String {
    text.to_lowercase()
}

pub fn ml_str_ascii_lower(text: &str) -> String {
    text.to_ascii_lowercase()
}

pub fn ml_str_upper(text: &str) -> String {
    text.to_uppercase()
}

pub fn ml_str_trim(text: &str) -> String {
    text.trim().to_string()
}

pub fn ml_str_replace(text: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        text.to_string()
    } else {
        text.replace(needle, replacement)
    }
}

pub fn ml_str_starts_with(text: &str, prefix: &str) -> bool {
    text.starts_with(prefix)
}

pub fn ml_str_ends_with(text: &str, suffix: &str) -> bool {
    text.ends_with(suffix)
}

// ---------------------------------------------------------------------------
// URL handling (also used for HTTP redirects).
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct MlUrl {
    scheme: String,
    host: String,
    port: u16,
    authority: String,
    path: String,
}

fn ml_parse_url(input: &str) -> Result<MlUrl, String> {
    if input.chars().any(|c| c.is_control() || c == ' ') {
        return Err("URL contains whitespace or control characters; percent-encode it".to_string());
    }
    let (scheme, rest) = input
        .split_once("://")
        .ok_or_else(|| format!("URL must contain http:// or https://: {input}"))?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(format!("unsupported URL scheme '{scheme}'"));
    }
    let authority_end = rest
        .find(|c| c == '/' || c == '?' || c == '#')
        .unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return Err("URL has no host".to_string());
    }
    // Userinfo is not needed by the browser and accepting it makes Host
    // header construction surprising.
    if authority.contains('@') {
        return Err("URL userinfo is not supported".to_string());
    }
    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let close = bracketed
            .find(']')
            .ok_or_else(|| "invalid IPv6 URL host".to_string())?;
        let host = bracketed[..close].to_string();
        let after = &bracketed[close + 1..];
        let port = if after.is_empty() {
            if scheme == "https" { 443 } else { 80 }
        } else {
            let port = after
                .strip_prefix(':')
                .ok_or_else(|| "invalid IPv6 URL authority".to_string())?
                .parse::<u16>()
                .map_err(|_| "invalid URL port".to_string())?;
            port
        };
        (host, port)
    } else if let Some((host, port_text)) = authority.rsplit_once(':') {
        if host.contains(':') {
            return Err("IPv6 hosts must be enclosed in brackets".to_string());
        }
        let port = port_text
            .parse::<u16>()
            .map_err(|_| "invalid URL port".to_string())?;
        (host.to_string(), port)
    } else {
        (authority.to_string(), if scheme == "https" { 443 } else { 80 })
    };
    if host.is_empty() {
        return Err("URL has no host".to_string());
    }
    let suffix = &rest[authority_end..];
    let without_fragment = suffix.split('#').next().unwrap_or("");
    let path = if without_fragment.is_empty() {
        "/".to_string()
    } else if without_fragment.starts_with('?') {
        format!("/{without_fragment}")
    } else {
        without_fragment.to_string()
    };
    Ok(MlUrl {
        scheme,
        host,
        port,
        authority: authority.to_string(),
        path,
    })
}

fn ml_normalize_url_path(path: &str) -> String {
    let (path_part, suffix) = match path.find(['?', '#']) {
        Some(index) => (&path[..index], &path[index..]),
        None => (path, ""),
    };
    let trailing_slash = path_part.ends_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in path_part.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    let mut normalized = String::from("/");
    normalized.push_str(&segments.join("/"));
    if trailing_slash && !normalized.ends_with('/') {
        normalized.push('/');
    }
    format!("{normalized}{suffix}")
}

/// Resolve a possibly relative link against a base URL.
pub fn ml_url_resolve(base: &str, relative: &str) -> String {
    let relative = relative.trim();
    if relative.starts_with("http://") || relative.starts_with("https://") {
        return relative.to_string();
    }
    let Ok(base_url) = ml_parse_url(base) else {
        return relative.to_string();
    };
    if let Some(rest) = relative.strip_prefix("//") {
        return format!("{}://{rest}", base_url.scheme);
    }
    if relative.starts_with('?') {
        let path = base_url.path.split('?').next().unwrap_or("/");
        return format!(
            "{}://{}{path}{relative}",
            base_url.scheme, base_url.authority
        );
    }
    if relative.starts_with('#') {
        let path = base_url.path.split('#').next().unwrap_or("/");
        return format!(
            "{}://{}{path}{relative}",
            base_url.scheme, base_url.authority
        );
    }
    let path = if relative.starts_with('/') {
        relative.to_string()
    } else {
        let base_path = base_url.path.split(['?', '#']).next().unwrap_or("/");
        let directory = base_path
            .rfind('/')
            .map(|index| &base_path[..=index])
            .unwrap_or("/");
        format!("{directory}{relative}")
    };
    format!(
        "{}://{}{}",
        base_url.scheme,
        base_url.authority,
        ml_normalize_url_path(&path)
    )
}

// ---------------------------------------------------------------------------
// Plain HTTP/1.1 transport.
// ---------------------------------------------------------------------------

fn ml_find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn ml_header_value<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

fn ml_decode_chunked(mut input: &[u8]) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    loop {
        let line_end = ml_find_bytes(input, b"\r\n")
            .or_else(|| ml_find_bytes(input, b"\n"))
            .ok_or_else(|| "truncated chunked response".to_string())?;
        let line = String::from_utf8_lossy(&input[..line_end]);
        let size_text = line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_text, 16)
            .map_err(|_| format!("invalid chunk size '{size_text}'"))?;
        let separator_len = if input.get(line_end..line_end + 2) == Some(b"\r\n") {
            2
        } else {
            1
        };
        input = &input[line_end + separator_len..];
        if size == 0 {
            return Ok(output);
        }
        if input.len() < size {
            return Err("truncated chunk data".to_string());
        }
        output.extend_from_slice(&input[..size]);
        input = &input[size..];
        if input.starts_with(b"\r\n") {
            input = &input[2..];
        } else if input.starts_with(b"\n") {
            input = &input[1..];
        } else {
            return Err("missing chunk terminator".to_string());
        }
    }
}

fn ml_fetch_http(url: &MlUrl) -> Result<MlResponse, String> {
    let address = (url.host.as_str(), url.port);
    let mut stream = TcpStream::connect(address)
        .map_err(|error| format!("cannot connect to {}:{}: {error}", url.host, url.port))?;
    let timeout = Some(Duration::from_secs(20));
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    let host_header = if (url.scheme == "http" && url.port == 80)
        || (url.scheme == "https" && url.port == 443)
    {
        url.authority.clone()
    } else {
        url.authority.clone()
    };
    let request = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: MathlogBrowser/0.1\r\nAccept: text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.1\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n",
        url.path, host_header
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("cannot send HTTP request: {error}"))?;
    let mut bytes = Vec::new();
    stream
        .take((ML_MAX_RESPONSE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read HTTP response: {error}"))?;
    if bytes.len() > ML_MAX_RESPONSE_BYTES {
        return Err("HTTP response exceeds 8 MiB limit".to_string());
    }
    let header_end = ml_find_bytes(&bytes, b"\r\n\r\n")
        .map(|index| (index, 4))
        .or_else(|| ml_find_bytes(&bytes, b"\n\n").map(|index| (index, 2)))
        .ok_or_else(|| "HTTP response has no header terminator".to_string())?;
    let header_text = String::from_utf8_lossy(&bytes[..header_end.0]);
    let mut lines = header_text.lines();
    let status_line = lines.next().unwrap_or("");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<i64>().ok())
        .ok_or_else(|| format!("invalid HTTP status line '{status_line}'"))?;
    let mut headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
    }
    let mut body = bytes[header_end.0 + header_end.1..].to_vec();
    if ml_header_value(&headers, "transfer-encoding")
        .map(|value| value.to_ascii_lowercase().contains("chunked"))
        .unwrap_or(false)
    {
        body = ml_decode_chunked(&body)?;
    } else if let Some(length) = ml_header_value(&headers, "content-length") {
        let length = length
            .parse::<usize>()
            .map_err(|_| "invalid Content-Length".to_string())?;
        body.truncate(length.min(body.len()));
    }
    if body.len() > ML_MAX_RESPONSE_BYTES {
        return Err("decoded HTTP response exceeds 8 MiB limit".to_string());
    }
    let content_type = ml_header_value(&headers, "content-type")
        .unwrap_or("")
        .to_string();
    Ok(MlResponse {
        body: String::from_utf8_lossy(&body).into_owned(),
        status,
        content_type,
        final_url: format!("{}://{}{}", url.scheme, url.authority, url.path),
        headers,
    })
}

// ---------------------------------------------------------------------------
// HTTPS transport.  Rust's standard library intentionally does not include a
// TLS implementation; on Linux the host runtime uses the system curl only for
// this boundary.  HTTP and all browser logic remain in Mathlog/native code.
// ---------------------------------------------------------------------------

fn ml_fetch_curl(url: &str) -> Result<MlResponse, String> {
    let marker = format!("__ML_MATHLOG_META_{}__", std::process::id());
    let write_out = format!(
        "\n{marker}\n%{{http_code}}\n%{{content_type}}\n%{{url_effective}}"
    );
    let output = std::process::Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--max-time",
            "20",
            "--max-filesize",
            "8388608",
            "--compressed",
            "--write-out",
            &write_out,
            "--",
            url,
        ])
        .output()
        .map_err(|error| format!("cannot start curl for HTTPS: {error}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if error.is_empty() {
            format!("curl failed with status {}", output.status)
        } else {
            error
        });
    }
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let marker_index = text
        .rfind(&marker)
        .ok_or_else(|| "curl returned no response metadata".to_string())?;
    let body = text[..marker_index].to_string();
    let metadata = &text[marker_index + marker.len()..];
    let mut fields = metadata.lines();
    let _empty = fields.next();
    let status = fields
        .next()
        .unwrap_or("0")
        .trim()
        .parse::<i64>()
        .unwrap_or(0);
    let content_type = fields.next().unwrap_or("").trim().to_string();
    let final_url = fields.next().unwrap_or(url).trim().to_string();
    Ok(MlResponse {
        body,
        status,
        content_type,
        final_url,
        headers: Vec::new(),
    })
}

fn ml_fetch(url: &str, redirect_count: usize) -> Result<MlResponse, String> {
    if redirect_count > ML_MAX_REDIRECTS {
        return Err("too many HTTP redirects".to_string());
    }
    let parsed = ml_parse_url(url)?;
    let mut response = if parsed.scheme == "https" {
        ml_fetch_curl(url)?
    } else {
        ml_fetch_http(&parsed)?
    };
    if matches!(response.status, 301 | 302 | 303 | 307 | 308) {
        if let Some(location) = ml_header_value(&response.headers, "location") {
            let next = ml_url_resolve(url, location);
            return ml_fetch(&next, redirect_count + 1);
        }
    }
    if response.final_url.is_empty() {
        response.final_url = url.to_string();
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_urls_without_losing_the_scheme() {
        assert_eq!(
            ml_url_resolve("http://example.com/a/b/page", "../next?x=1"),
            "http://example.com/a/next?x=1"
        );
        assert_eq!(
            ml_url_resolve("https://example.com/a/", "/root"),
            "https://example.com/root"
        );
        assert_eq!(
            ml_url_resolve("http://example.com/a/", "//other.example/x"),
            "http://other.example/x"
        );
    }

    #[test]
    fn byte_scanning_preserves_utf8_boundaries() {
        let text = "a<é>z";
        assert_eq!(ml_str_byte_len(text), 6);
        assert_eq!(ml_str_find_byte(text, "<", 0), 1);
        assert_eq!(ml_str_slice_bytes(text, 2, 4), "é");
        assert_eq!(ml_str_find_byte(text, ">", 0), 4);
    }

    #[test]
    fn rejects_unencoded_url_whitespace() {
        assert!(ml_parse_url("http://example.com/a b").is_err());
        assert!(ml_parse_url("http://example.com/\r\nX: y").is_err());
    }

    #[test]
    fn javascript_number_conversion_handles_special_values() {
        assert_eq!(ml_str_to_f64(" 2.5 "), 2.5);
        assert_eq!(ml_str_to_f64("Infinity"), f64::INFINITY);
        assert!(ml_str_to_f64("not-a-number").is_nan());
        assert_eq!(ml_format_f64(-0.0), "0");
        assert_eq!(ml_format_f64(f64::INFINITY), "Infinity");
    }

    #[test]
    fn browser_facade_stores_dom_and_state_values() {
        let id = format!("mathlog-test-{}", std::process::id());
        assert_eq!(ml_dom_set_text(&id, "hello"), 0);
        assert_eq!(ml_dom_get_text(&id), "hello");
        assert_eq!(ml_dom_set_value(&id, "value"), 0);
        assert_eq!(ml_dom_get_value(&id), "value");
        assert_eq!(ml_js_state_set(&id, "a;b=c"), 0);
        assert_eq!(ml_js_state_get(&id), "a;b=c");
        assert_eq!(ml_dom_alert("notice"), 0);
    }
}
