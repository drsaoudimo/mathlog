use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::thread;

#[test]
fn native_browser_fetches_renders_and_extracts_links() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test HTTP server");
    let address = listener.local_addr().expect("test server address");
    let server = thread::spawn(move || {
        // The first request exercises redirect handling; the second serves the
        // document whose relative link must use the final URL as its base.
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept browser request");
            let mut request = [0u8; 2048];
            let count = stream.read(&mut request).expect("read browser request");
            let request_text = String::from_utf8_lossy(&request[..count]);
            if request_text.starts_with("GET /redirect ") {
                let response = "HTTP/1.1 302 Found\r\nLocation: /page\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                stream.write_all(response.as_bytes()).expect("write redirect");
                continue;
            }
            let body = concat!(
                "<!doctype html><html><head><title>Test &amp; Page</title>",
                "<style>body{display:none}</style><script>bad()</script></head>",
                "<body><h1>Hello</h1><p>A&nbsp;B</p>",
                "<a href='../next'>Next <b>page</b></a>",
                "<abbr href='/not-a-link'>not a link</abbr></body></html>"
            );
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).expect("write response");
        }
    });

    let out_dir = std::env::temp_dir().join(format!(
        "mathlog-browser-integration-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&out_dir);
    let status = Command::new(env!("CARGO_BIN_EXE_mlc"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "build",
            "browser/mathlog_browser.mlog",
            "--target",
            "rust",
            "-o",
            out_dir.to_str().expect("temporary path"),
        ])
        .status()
        .expect("run mlc browser build");
    assert!(status.success(), "browser build failed");

    let output = Command::new(out_dir.join("app"))
        .arg(format!("http://{address}/redirect"))
        .arg("--links")
        .output()
        .expect("run native browser");
    assert!(output.status.success(), "browser failed: {output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(&format!("[200] http://{address}/page")),
        "browser did not use the redirect's final URL: {stdout}"
    );
    assert!(stdout.contains("Test & Page"), "missing decoded title: {stdout}");
    assert!(stdout.contains("Hello"), "missing rendered heading: {stdout}");
    assert!(stdout.contains("A B"), "missing normalized text: {stdout}");
    assert!(!stdout.contains("bad()"), "script body was rendered: {stdout}");
    assert!(stdout.contains("Next page"), "missing anchor label: {stdout}");
    assert!(
        stdout.contains(&format!("http://{address}/next")),
        "missing resolved link: {stdout}"
    );
    assert!(!stdout.contains("not-a-link"), "abbr was treated as a link: {stdout}");
    server.join().expect("test HTTP server thread");
}
