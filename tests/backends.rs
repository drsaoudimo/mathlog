// Régression : chaque exemple doit produire la même sortie avec
//   - l'interpréteur (bootstrap)
//   - le backend C natif (gcc)
//   - le backend JS (Node / navigateur)
// Si un backend diverge, ce test échoue — c'est le garde-fou des cibles multiples.
use std::path::Path;
use std::process::Command;

fn examples_dir() -> String {
    format!("{}/examples", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn all_examples_match_across_backends() {
    let dir = examples_dir();
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("examples/") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("mlog") {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let src = std::fs::read_to_string(&path).expect("read example");
        let expected = mathlog::run_source(&src)
            .unwrap_or_else(|e| panic!("{name}: interpreter: {e}"))
            .output;
        let mir = mathlog::mir_of_source(&src).expect("MIR");

        let c = mathlog::mir_backend::build_and_run_c(&mathlog::mir_backend::emit_c(&mir))
            .unwrap_or_else(|e| panic!("{name}: C backend: {e}"));
        assert_eq!(expected, c, "{name}: native C backend differs");

        let js = mathlog::mir_backend::build_and_run_js(&mathlog::mir_backend::emit_js(&mir))
            .unwrap_or_else(|e| panic!("{name}: JS backend: {e}"));
        assert_eq!(expected, js, "{name}: JS backend differs");

        let rust = mathlog::mir_backend::build_and_run_rs(&mathlog::mir_backend::emit_rs(&mir))
            .unwrap_or_else(|e| panic!("{name}: Rust backend: {e}"));
        assert_eq!(expected, rust, "{name}: Rust backend differs");

        checked += 1;
    }
    assert!(checked >= 8, "expected at least 8 examples, found {checked}");
}

#[test]
fn web_artifact_is_runnable_js() {
    let mir = mathlog::mir_of_source("fn main() -> i32 { print(6 * 7); return 0; }")
        .expect("MIR");
    let js = mathlog::mir_backend::emit_js(&mir);
    // le généré doit appeler main et exposer un module pour Node
    assert!(js.contains("function main"), "missing main in JS:\n{js}");
    assert!(js.contains("ml_main()"), "missing entry point");
    let out = mathlog::mir_backend::build_and_run_js(&js).expect("run JS artifact");
    assert_eq!(out, "42\n");
}

#[test]
fn web_index_html_refers_to_app_js() {
    let dir = std::env::temp_dir().join("mllog_web_check");
    let _ = std::fs::remove_dir_all(&dir);
    let status = Command::new(env!("CARGO_BIN_EXE_mlc"))
        .args([
            "build",
            &format!("{}/hello.mlog", examples_dir()),
            "--target",
            "js",
            "-o",
            dir.to_str().unwrap(),
        ])
        .status()
        .expect("run mlc build");
    assert!(status.success(), "mlc build --target js failed");
    let js = std::fs::read_to_string(dir.join("app.js")).expect("app.js");
    let html = std::fs::read_to_string(dir.join("index.html")).expect("index.html");
    assert!(js.contains("function main"));
    assert!(html.contains("<script src=\"app.js\">"));
    assert!(Path::new(&dir.join("app.js")).exists());
}