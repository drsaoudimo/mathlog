// WASM builds keep the Mathlog front end and pure language tests available.
// Operating-system facilities are native-only; these stubs make that boundary
// explicit instead of allowing a wasm build to fail with unresolved symbols.

pub fn ml_args_count() -> i64 { 0 }
pub fn ml_array_push(mut values: Vec<String>, value: String) -> Vec<String> { values.push(value); values }
pub fn ml_array_join(values: &[String], separator: &str) -> String { values.join(separator) }
pub fn ml_format_i64(value: i64) -> String { value.to_string() }
pub fn ml_str_to_f64(text: &str) -> f64 {
    match text.trim() {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        "NaN" => f64::NAN,
        other => other.parse::<f64>().unwrap_or(f64::NAN),
    }
}
pub fn ml_format_f64(value: f64) -> String {
    if value == 0.0 { return "0".to_string(); }
    if value.is_nan() { "NaN".to_string() }
    else if value == f64::INFINITY { "Infinity".to_string() }
    else if value == f64::NEG_INFINITY { "-Infinity".to_string() }
    else { value.to_string() }
}
pub fn ml_arg_at(_index: i64) -> String { String::new() }
pub fn ml_http_get(_url: &str) -> String { String::new() }
pub fn ml_http_status() -> i64 { 0 }
pub fn ml_http_content_type() -> String { String::new() }
pub fn ml_http_final_url() -> String { String::new() }
pub fn ml_http_error() -> String { "host I/O is unavailable on wasm".to_string() }
pub fn ml_http_header(_name: &str) -> String { String::new() }
pub fn ml_file_read(_path: &str) -> String { String::new() }
pub fn ml_file_write(_path: &str, _contents: &str) -> i64 { -1 }
pub fn ml_file_error() -> String { "host I/O is unavailable on wasm".to_string() }
pub fn ml_read_line() -> String { String::new() }
pub fn ml_eprint(_text: &str) -> i64 { 0 }
pub fn ml_getenv(_name: &str) -> String { String::new() }
pub fn ml_dom_set_html(_html: &str) -> i64 { 0 }
pub fn ml_dom_set_inner_html(_id: &str, _html: &str) -> i64 { 0 }
pub fn ml_dom_set_text(_id: &str, _text: &str) -> i64 { 0 }
pub fn ml_dom_get_text(_id: &str) -> String { String::new() }
pub fn ml_dom_set_value(_id: &str, _value: &str) -> i64 { 0 }
pub fn ml_dom_get_value(_id: &str) -> String { String::new() }
pub fn ml_dom_alert(_text: &str) -> i64 { 0 }
pub fn ml_js_state_get(_key: &str) -> String { String::new() }
pub fn ml_js_state_set(_key: &str, _value: &str) -> i64 { 0 }
pub fn ml_str_find(_text: &str, _needle: &str) -> i64 { -1 }
pub fn ml_str_byte_len(text: &str) -> i64 { text.len() as i64 }
pub fn ml_str_find_byte(_text: &str, _needle: &str, _start: i64) -> i64 { -1 }
pub fn ml_str_slice_bytes(_text: &str, _start: i64, _end: i64) -> String { String::new() }
pub fn ml_str_lower(text: &str) -> String { text.to_lowercase() }
pub fn ml_str_ascii_lower(text: &str) -> String { text.to_ascii_lowercase() }
pub fn ml_str_upper(text: &str) -> String { text.to_uppercase() }
pub fn ml_str_trim(text: &str) -> String { text.trim().to_string() }
pub fn ml_str_replace(text: &str, _needle: &str, _replacement: &str) -> String { text.to_string() }
pub fn ml_str_starts_with(text: &str, prefix: &str) -> bool { text.starts_with(prefix) }
pub fn ml_str_ends_with(text: &str, suffix: &str) -> bool { text.ends_with(suffix) }
pub fn ml_url_resolve(_base: &str, relative: &str) -> String { relative.to_string() }
