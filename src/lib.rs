pub mod a1;
pub mod ast;
pub mod error;
pub mod interpreter;
pub mod lexer;
pub mod mir;
pub mod mir_backend;
pub mod parser;
pub mod semantic;
pub mod span;
pub mod type_checker;
pub mod value;

pub use error::{MathlogError, Result};
pub use interpreter::Interpreter;
pub use parser::{parse, parse_expression_source};
pub use semantic::SemanticInfo;
pub use type_checker::{TypeInfo, ValueType};
pub use value::Value;

use ast::Program;

#[derive(Clone, Debug)]
pub struct Analysis {
    pub semantic: SemanticInfo,
    pub types: TypeInfo,
    pub mir: mir::MirModule,
}

/// Run the complete bootstrap front end through MIR lowering.
pub fn analyze_program(program: &Program) -> Result<Analysis> {
    let semantic = semantic::analyze(program)?;
    let types = type_checker::check(program, &semantic)?;
    let mir = mir::lower(program, &types)?;
    Ok(Analysis {
        semantic,
        types,
        mir,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunResult {
    pub value: Value,
    pub output: String,
}

/// Parse and execute a complete Mathlog source file.
pub fn run_source(source: &str) -> Result<RunResult> {
    let program = parse(source)?;
    run_program(&program)
}

/// Execute an already parsed program with a fresh interpreter.
pub fn run_program(program: &Program) -> Result<RunResult> {
    // Keep execution behind the same semantic and type-checking front end as
    // `mlc check`; the interpreter remains the bootstrap execution backend.
    let _analysis = analyze_program(program)?;
    let mut interpreter = Interpreter::new();
    let value = interpreter.execute_program(program)?;
    Ok(RunResult {
        value,
        output: interpreter.take_output(),
    })
}

/// Render the MIR of a source file (front end only, no execution).
pub fn mir_of_source(source: &str) -> Result<String> {
    let program = parse(source)?;
    let analysis = analyze_program(&program)?;
    Ok(analysis.mir.render())
}

/// Evaluate one REPL input while preserving definitions in `interpreter`.
/// A trailing semicolon is added for expression/let shorthand when needed.
pub fn eval_repl_line(interpreter: &mut Interpreter, source: &str) -> Result<Value> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return Ok(Value::Nil);
    }
    let mut input = source.to_string();
    if !trimmed.ends_with(';') && !trimmed.ends_with('}') {
        input.push(';');
    }
    let program = parse(&input)?;
    interpreter.execute_repl(&program)
}

/// Render a diagnostic with line and column information for CLI users.
pub fn format_diagnostic(source: &str, error: &MathlogError) -> String {
    let Some(span) = error.span else {
        return error.to_string();
    };
    let start = span.start.min(source.len());
    let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[start..]
        .find('\n')
        .map_or(source.len(), |index| start + index);
    let line = source[..start].bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = source[line_start..start].chars().count() + 1;
    let source_line = &source[line_start..line_end];
    let line_label = format!("{:>width$}", line, width = line.to_string().len());
    let blank_gutter = " ".repeat(line_label.len());
    let caret_padding = " ".repeat(column.saturating_sub(1));
    format!(
        "error: {}\n  --> {}:{}\n{} |\n{} | {}\n{} | {}^",
        error.message,
        line,
        column,
        blank_gutter,
        line_label,
        source_line,
        blank_gutter,
        caret_padding
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_a_complete_program() {
        let result = run_source(
            "fn main() -> i32 { let x: f64 = 25.5; let y: f64 = 10.5; print(x * y); return 0; }",
        )
        .unwrap();
        assert_eq!(result.output, "267.75\n");
        assert_eq!(result.value, Value::I32(0));
    }

    #[test]
    fn for_loop_runs_with_break_continue_and_nested() {
        let result = run_source(
            "fn main() -> i32 { let mut s: i32 = 0; for i in 0..5 { s = s + i; } print(s); \
             let mut t: i32 = 0; for j in 1..=5 { t = t + j; } print(t); \
             let mut e: i32 = 0; for k in 0..10 { if k % 2 == 1 { continue; } if k == 8 { break; } e = e + k; } print(e); \
             return 0; }",
        )
        .unwrap();
        assert_eq!(result.output, "10\n15\n12\n");
        assert_eq!(result.value, Value::I32(0));
    }

    #[test]
    fn for_loop_variable_is_immutable() {
        let program = parse(
            "fn main() -> i32 { for i in 0..3 { i = 99; } return 0; }",
        )
        .unwrap();
        assert!(analyze_program(&program).is_err());
        assert!(run_source("fn main() -> i32 { for i in 0..3 { i = 99; } return 0; }").is_err());
    }

    #[test]
    fn compound_assignment_works() {
        let result = run_source(
            "fn main() -> i32 { let mut x: i32 = 1; x += 2; x *= 3; x -= 4; x /= 2; x %= 3; print(x); return 0; }",
        )
        .unwrap();
        assert_eq!(result.output, "2\n");
        assert_eq!(result.value, Value::I32(0));
    }

    #[test]
    fn foreach_over_array_works() {
        let result = run_source(
            "fn main() -> i32 { let fruits = [\"a\", \"b\", \"c\"]; let mut n: i32 = 0; foreach f in fruits { n = n + 1; } print(n); \
             let mut evens: i32 = 0; foreach v in [1, 2, 3, 4, 5, 6] { if v % 2 == 1 { continue; } if v == 6 { break; } evens = evens + v; } print(evens); \
             let mut acc: i32 = 0; foreach x in [1, 2, 3, 4] { acc += x; } print(acc); return 0; }",
        )
        .unwrap();
        assert_eq!(result.output, "3\n6\n10\n");
        assert_eq!(result.value, Value::I32(0));
    }

    #[test]
    fn repl_preserves_bindings() {
        let mut interpreter = Interpreter::new();
        eval_repl_line(&mut interpreter, "let mut x = 2").unwrap();
        let value = eval_repl_line(&mut interpreter, "x = x + 3").unwrap();
        assert_eq!(value, Value::I32(5));
        assert_eq!(eval_repl_line(&mut interpreter, "x").unwrap(), Value::I32(5));
    }

    #[test]
    fn front_end_rejects_errors_before_execution() {
        let program = parse("let x: i32 = 1.0;").unwrap();
        assert!(analyze_program(&program).is_err());
        assert!(run_source("let x: i32 = 1.0;").is_err());
    }

    #[test]
    fn diagnostic_contains_line_and_column() {
        let source = "let x = ;\n";
        let error = parse(source).unwrap_err();
        let rendered = format_diagnostic(source, &error);
        assert!(rendered.contains("--> 1:9"), "{rendered}");
    }

    #[test]
    fn math_builtins_work() {
        let result = run_source(
            "fn main() -> i32 { \
                print(sin(0.0)); \
                print(cos(0.0)); \
                print(sqrt(16.0)); \
                print(pi()); \
                print(floor(3.7)); \
                print(ceil(3.2)); \
                print(round(3.5)); \
                print(abs(-4.0)); \
                print(format_hm(372.5)); \
                print(format_hm(-10.0)); \
                return 0; \
            }",
        )
        .unwrap();
        assert_eq!(
            result.output,
            "0\n1\n4\n3.141592653589793\n3\n4\n4\n4\n06:12\n23:50\n"
        );
        assert_eq!(result.value, Value::I32(0));
    }

    #[test]
    fn math_builtins_reject_wrong_arguments() {
        assert!(run_source("sin();").is_err());
        assert!(run_source("sin(1, 2);").is_err());
        assert!(run_source("floor(\"x\");").is_err());
        assert!(run_source("pi(1);").is_err());
        assert!(run_source("format_hm();").is_err());
    }

    #[test]
    fn adhan_matches_reference_times() {
        // Cairo, 2026-12-28, tz +2, MWL angles (Fajr 18, Isha 17), Asr standard.
        let source = include_str!("../examples/adhan.mlog");
        let result = run_source(source).unwrap();
        assert_eq!(
            result.output,
            "Fajr: 05:24\nDhuhr: 11:57\nAsr: 14:44\nMaghrib: 17:02\nIsha: 18:23\n"
        );
    }

    #[test]
    fn array_element_assignment_works() {
        let result = run_source(
            "fn main() -> i32 { let mut a = [10, 20, 30]; a[1] = 99; print(a[0]); print(a[1]); print(a[2]); return 0; }",
        )
        .unwrap();
        assert_eq!(result.output, "10\n99\n30\n");
        assert_eq!(result.value, Value::I32(0));
    }

    #[test]
    fn array_element_assignment_errors() {
        assert!(run_source("fn main() -> i32 { let a = [1, 2, 3]; a[0] = 9; return 0; }").is_err()); // immutable
        assert!(run_source("fn main() -> i32 { let mut a = [1, 2, 3]; a[5] = 9; return 0; }").is_err()); // out of bounds (runtime)
        assert!(run_source("fn main() -> i32 { let mut a = [1, 2, 3]; a[\"x\"] = 9; return 0; }").is_err()); // non-int index (type)
        assert!(run_source("fn main() -> i32 { let mut a = [1, 2, 3]; a[0] = 1.5; return 0; }").is_err()); // type mismatch
    }

    #[test]
    fn structs_and_enums_through_full_pipeline() {
        let source = r#"
            struct Point { x: i32, y: i32 }
            enum Color { Red, Green }
            enum Shape { Circle(f64), Square(i32) }
            fn scale(p: Point, k: i32) -> Point {
                let mut q = Point { x: p.x * k, y: p.y * k };
                q.x = q.x + 1;
                return q;
            }
            fn classify(c: Color) -> i32 {
                if c == Color.Red { return 1; }
                return 2;
            }
            fn main() -> i32 {
                let p = Point { x: 2, y: 3 };
                let q = scale(p, 10);
                let c = Color.Green;
                let s = Shape.Square(7);
                print(q.x);
                print(q.y);
                print(classify(c));
                print(s == Shape.Square(7));
                return 0;
            }
        "#;
        let result = run_source(source).unwrap();
        assert_eq!(result.value, Value::I32(0));
        assert_eq!(result.output, "21\n30\n2\ntrue\n");
    }

    #[test]
    fn rejects_struct_and_enum_type_errors() {
        // unknown field on a struct value
        assert!(run_source("struct P { x: i32 } fn main() -> i32 { let p = P { x: 1 }; return p.y; }").is_err());
        // enum variant arity mismatch
        assert!(run_source("enum E { A(i32) } fn main() -> i32 { let e = E.A(1, 2); return 0; }").is_err());
        // assigning to an immutable variable's field
        assert!(run_source("struct P { x: i32 } fn main() -> i32 { let p = P { x: 1 }; p.x = 2; return 0; }").is_err());
        // extra field in a struct literal
        assert!(run_source("struct P { x: i32 } fn main() -> i32 { let p = P { x: 1, y: 2 }; return 0; }").is_err());
        // missing field in a struct literal
        assert!(run_source("struct P { x: i32 } fn main() -> i32 { let p = P {}; return 0; }").is_err());
        // unknown type name in a declaration
        assert!(run_source("struct P { x: Nope } fn main() -> i32 { let p = P { x: 1 }; return 0; }").is_err());
    }
}
