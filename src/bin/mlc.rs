use mathlog::{analyze_program, format_diagnostic, load_program, run_program};
use std::env;
use std::fs;
use std::process::ExitCode;

fn usage() {
    println!(
        "Mathlog bootstrap driver\n\nUsage:\n  mlc check <file.mlog>   Semantic/type check and lower MIR\n  mlc mir   <file.mlog>   Print Mathlog IR\n  mlc run   <file.mlog>   Execute with the bootstrap interpreter\n  mlc --help"
    );
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        usage();
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        usage();
        return ExitCode::FAILURE;
    }
    let source = match fs::read_to_string(&args[1]) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("error: cannot read '{}': {error}", args[1]);
            return ExitCode::FAILURE;
        }
    };
    match args[0].as_str() {
        "check" => match load_program(&args[1]).and_then(|program| analyze_program(&program)) {
            Ok(_) => {
                println!("ok: {}", args[1]);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{}", format_diagnostic(&source, &error));
                ExitCode::FAILURE
            }
        },
        "mir" => match load_program(&args[1]).and_then(|program| analyze_program(&program)) {
            Ok(analysis) => {
                print!("{}", analysis.mir.render());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{}", format_diagnostic(&source, &error));
                ExitCode::FAILURE
            }
        },
        "run" => match load_program(&args[1]).and_then(|program| run_program(&program)) {
            Ok(result) => {
                print!("{}", result.output);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{}", format_diagnostic(&source, &error));
                ExitCode::FAILURE
            }
        },
        _ => {
            usage();
            ExitCode::FAILURE
        }
    }
}
