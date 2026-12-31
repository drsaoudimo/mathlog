use std::process::Command;

#[test]
fn graphical_browser_generated_javascript_runs_dom_and_events() {
    let out_dir = std::env::temp_dir().join(format!(
        "mathlog-web-browser-integration-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&out_dir);
    let status = Command::new(env!("CARGO_BIN_EXE_mlc"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "build",
            "browser/mathlog_web.mlog",
            "--target",
            "js",
            "-o",
            out_dir.to_str().expect("temporary output path"),
        ])
        .status()
        .expect("run mlc graphical browser build");
    assert!(status.success(), "graphical browser build failed");

    let output = Command::new("node")
        .arg("browser/smoke.js")
        .arg(out_dir.join("app.js"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run graphical browser smoke test");
    assert!(
        output.status.success(),
        "graphical browser smoke test failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let ui_output = Command::new("node")
        .arg("browser/ui_smoke.js")
        .arg(out_dir.join("app.js"))
        .arg("browser/index.html")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run graphical shell smoke test");
    let _ = std::fs::remove_dir_all(&out_dir);
    assert!(
        ui_output.status.success(),
        "graphical shell smoke test failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&ui_output.stdout),
        String::from_utf8_lossy(&ui_output.stderr)
    );
}
