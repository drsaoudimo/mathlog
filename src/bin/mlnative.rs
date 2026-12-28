// Backend natif : MIR -> C -> gcc -> exécution.
// Le squelette de génération est partagé avec la cible JS (mir_backend::Backend),
// donc ajouter une cible (wasm/Java/C#) ne réécrit pas le parcours MIR.
use mathlog::mir_backend::{build_and_run_c, emit_c, emit_js, run_source_target};
use std::fs;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let show_c = args.iter().any(|a| a == "--c");
    let to_js = args.iter().any(|a| a == "--js");
    let input = args.iter().skip(1).find(|a| !a.starts_with('-'));

    let mir = match input {
        Some(p) => {
            let src = fs::read_to_string(p).unwrap_or_default();
            if src.contains("block0:") {
                src
            } else {
                // accept aussi une source .mlog directement
                match run_source_target(&src, "c") {
                    Ok(out) => {
                        print!("{out}");
                        return;
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                }
            }
        }
        None => "fn main() -> i32 { return 6 * 7; }".into(),
    };

    if to_js {
        print!("{}", emit_js(&mir));
        return;
    }
    let c = emit_c(&mir);
    if show_c {
        print!("{c}");
        return;
    }
    match build_and_run_c(&c) {
        Ok(out) => print!("{out}"),
        Err(e) => eprintln!("{e}"),
    }
}