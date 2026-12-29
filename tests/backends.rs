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
    // corpus de parité : les 8 exemples cœur (les mini_* sont des fixtures
    // d'autocompilation, hors du corpus de parité multi-backends)
    let core = [
        "adhan",
        "arrays",
        "capabilities",
        "factorial",
        "first_app",
        "foreach",
        "for_loop",
        "hello",
        "structs",
        "enums",
    ];
    let mut checked = 0;
    for name in core {
        let path = format!("{}/{}.mlog", examples_dir(), name);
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

        // Le backend Rust ne supporte pas encore les types utilisateurs
        // (struct/enum) : on le teste sur le corpus cœur, et on le saute
        // explicitement (avec mention) pour ces exemples.
        let has_user_types = mir.lines().any(|line| {
            let t = line.trim();
            t.starts_with("struct ") || t.starts_with("enum ")
        });
        if has_user_types {
            println!("{name}: Rust backend skipped (user types not yet supported)");
        } else {
            let rust = mathlog::mir_backend::build_and_run_rs(&mathlog::mir_backend::emit_rs(&mir))
                .unwrap_or_else(|e| panic!("{name}: Rust backend: {e}"));
            assert_eq!(expected, rust, "{name}: Rust backend differs");
        }

        checked += 1;
    }
    assert_eq!(checked, 10, "expected the 10 parity examples");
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