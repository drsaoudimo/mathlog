use mathlog::mir_backend::{build_and_run_c, build_and_run_js, build_and_run_rs, emit_c, emit_js, emit_rs};
use mathlog::{analyze_program, format_diagnostic, load_program, run_program};
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

fn usage() {
    println!(
        "Mathlog bootstrap driver\n\
         \nUsage:\n\
         \x20 mlc check <file.mlog>              semantic/type check\n\
         \x20 mlc mir   <file.mlog>              print Mathlog IR\n\
         \x20 mlc run   <file.mlog>              execute with the bootstrap interpreter
                  \x20 mlc run   <file.mlog> --target c|js|rust  compile (C/gcc, JS/Node, Rust/rustc) and run
                  \x20 mlc build <file.mlog> --target c|js|rust [-o dir] [--run]
         \x20                                       emit artifacts (and run with --run)\n\
         \x20 mlc --help"
    );
}

fn trim_ext(p: &str) -> String {
    Path::new(p)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string()
}

fn run_js(mir: &str) -> Result<String, String> {
    build_and_run_js(&emit_js(mir))
}

fn run_c(mir: &str) -> Result<String, String> {
    build_and_run_c(&emit_c(mir))
}

fn run_rs(mir: &str) -> Result<String, String> {
    build_and_run_rs(&emit_rs(mir))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return ExitCode::FAILURE;
    }
    if args[0] == "--help" || args[0] == "-h" {
        usage();
        return ExitCode::SUCCESS;
    }
    let cmd = args[0].as_str();
    let mut target = String::from("js");
    let mut target_set = false;
    let mut out: Option<String> = None;
    let mut want_run = false;
    let mut path: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--target" | "-t" => {
                i += 1;
                target = args.get(i).cloned().unwrap_or_default();
                target_set = true;
            }
            "-o" | "--out" => {
                i += 1;
                out = args.get(i).cloned();
            }
            "--run" => want_run = true,
            other if other.starts_with('-') => {
                eprintln!("error: unknown option '{other}'");
                return ExitCode::FAILURE;
            }
            other => path = Some(other.to_string()),
        }
        i += 1;
    }
    let path = match path {
        Some(p) => p,
        None => {
            usage();
            return ExitCode::FAILURE;
        }
    };
    let source = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(error) => {
            eprintln!("error: cannot read '{path}': {error}");
            return ExitCode::FAILURE;
        }
    };
    // `load_program` expands `use "path";` imports before analysis
    let program = match load_program(&path) {
        Ok(p) => p,
        Err(error) => {
            eprintln!("{}", format_diagnostic(&source, &error));
            return ExitCode::FAILURE;
        }
    };
    let mir = match analyze_program(&program) {
        Ok(analysis) => analysis.mir.render(),
        Err(error) => {
            eprintln!("{}", format_diagnostic(&source, &error));
            return ExitCode::FAILURE;
        }
    };

    match cmd {
        "check" => {
            println!("ok: {path}");
            ExitCode::SUCCESS
        }
        "mir" => {
            print!("{mir}");
            ExitCode::SUCCESS
        }
        "run" => {
            // sans --target, `run` utilise l'interpréteur (comportement d'origine)
            if !target_set {
                match run_program(&program) {
                    Ok(result) => {
                        print!("{}", result.output);
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{}", format_diagnostic(&source, &error));
                        ExitCode::FAILURE
                    }
                }
            } else if target == "js" {
                match run_js(&mir) {
                    Ok(output) => {
                        print!("{output}");
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::FAILURE
                    }
                }
            } else if target == "rust" {
                match run_rs(&mir) {
                    Ok(output) => {
                        print!("{output}");
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::FAILURE
                    }
                }
            } else {
                match run_c(&mir) {
                    Ok(output) => {
                        print!("{output}");
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::FAILURE
                    }
                }
            }
        }
        "build" => {
            let dir = out.unwrap_or_else(|| format!("{}-{target}", trim_ext(&path)));
            if let Err(e) = fs::create_dir_all(&dir) {
                eprintln!("error: cannot create '{dir}': {e}");
                return ExitCode::FAILURE;
            }
            if target == "js" {
                let js = emit_js(&mir);
                fs::write(Path::new(&dir).join("app.js"), &js).expect("write app.js");
                let html = format!(
                    "<!doctype html>\n<meta charset=\"utf-8\">\n<title>Mathlog — {}</title>\n\
                     <style>body{{font-family:system-ui;margin:2rem}}pre{{background:#111;color:#eee;\n\
                     padding:1rem;border-radius:8px;min-height:12rem;white-space:pre-wrap}}</style>\n\
                     <h1>Mathlog</h1>\n<pre id=\"out\"></pre>\n<script src=\"app.js\"></script>\n",
                    trim_ext(&path)
                );
                fs::write(Path::new(&dir).join("index.html"), html).expect("write index.html");
                if want_run {
                    match build_and_run_js(&js) {
                        Ok(output) => {
                            print!("{output}");
                            return ExitCode::SUCCESS;
                        }
                        Err(error) => {
                            eprintln!("{error}");
                            return ExitCode::FAILURE;
                        }
                    }
                }
                println!("écrit : {dir}/app.js et {dir}/index.html");
                return ExitCode::SUCCESS;
            }
            if target == "rust" {
                let rs = emit_rs(&mir);
                fs::write(Path::new(&dir).join("main.rs"), &rs).expect("write main.rs");
                let ok = Command::new("rustc")
                    .arg("-O")
                    .arg(Path::new(&dir).join("main.rs"))
                    .arg("-o")
                    .arg(Path::new(&dir).join("app"))
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                if !ok {
                    eprintln!("error: rustc compile failed");
                    return ExitCode::FAILURE;
                }
                if want_run {
                    match Command::new(Path::new(&dir).join("app")).output() {
                        Ok(output) => {
                            print!(
                                "{}{}",
                                String::from_utf8_lossy(&output.stdout),
                                String::from_utf8_lossy(&output.stderr)
                            );
                            return ExitCode::SUCCESS;
                        }
                        Err(error) => {
                            eprintln!("error: {error}");
                            return ExitCode::FAILURE;
                        }
                    }
                }
                println!("écrit : {dir}/main.rs et {dir}/app");
                return ExitCode::SUCCESS;
            }
            let c = emit_c(&mir);
            fs::write(Path::new(&dir).join("main.c"), &c).expect("write main.c");
            let ok = Command::new("gcc")
                .arg(Path::new(&dir).join("main.c"))
                .arg("-o")
                .arg(Path::new(&dir).join("app"))
                .arg("-lm")
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok {
                eprintln!("error: gcc compile failed");
                return ExitCode::FAILURE;
            }
            if want_run {
                match Command::new(Path::new(&dir).join("app")).output() {
                    Ok(output) => {
                        print!(
                            "{}{}",
                            String::from_utf8_lossy(&output.stdout),
                            String::from_utf8_lossy(&output.stderr)
                        );
                        return ExitCode::SUCCESS;
                    }
                    Err(error) => {
                        eprintln!("error: {error}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            println!("écrit : {dir}/main.c et {dir}/app");
            ExitCode::SUCCESS
        }
        _ => {
            usage();
            ExitCode::FAILURE
        }
    }
}