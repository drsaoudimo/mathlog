// Backend native (المرحلة 1) — C-emission عبر gcc (خفيف، بدون LLVM).
// الهدف: توليد كود native من MIR. تدعم تدفق تحكم / convert / mut / إسناد /
// index / call بوسائط / len / arrays / strings / كل العمليات الثنائية / النصوص.
use std::collections::HashMap;
use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let show_c = args.iter().any(|a| a == "--c");
    let input_path = args.iter().skip(1).find(|a| !a.starts_with('-'));
    let program = match input_path {
        Some(p) => mathlog::load_program(p),
        None => mathlog::parse("fn main() -> i32 { return 6 * 7; }"),
    };
    let mir = match program.and_then(|prog| mathlog::analyze_program(&prog)) {
        Ok(analysis) => analysis.mir.render(),
        Err(e) => {
            eprintln!("error: {e}");
            return;
        }
    };
    match compile_to_c_source(&mir) {
        Ok(c) => {
            if show_c { print!("{c}"); return; }
            match build_and_run_c(&c) {
                Ok(out) => {
                    print!("{}", String::from_utf8_lossy(&out.stdout));
                    if !out.stderr.is_empty() {
                        eprint!("{}", String::from_utf8_lossy(&out.stderr));
                    }
                }
                Err(e) => eprintln!("build/run failed: {e}"),
            }
        }
        Err(e) => eprintln!("codegen not implemented: {e}"),
    }
}

fn is_string_type(t: &str) -> bool {
    let t = t.trim();
    t == "string" || t.starts_with("array<string") || t == "&string"
}

fn c_type(t: &str) -> &'static str {
    match t.trim() {
        "string" | "&string" => "const char*",
        "f32" | "f64" | "float" | "double" | "f" => "double",
        "i8" | "i16" | "i32" | "i64" | "usize" | "isize" | "u8" | "u16" | "u32" | "u64" | "i" | "u" => "long long",
        "bool" => "_Bool",
        _ if t.starts_with("array<") => "const char*",
        _ => "double",
    }
}

fn cast_of(t: &str) -> &'static str {
    match t.trim() {
        "f32" | "f64" | "float" | "double" | "f" => "(double)",
        "i8" | "i16" | "i32" | "i64" | "usize" | "isize" | "u8" | "u16" | "u32" | "u64" | "i" | "u" => "(long long)",
        "bool" => "(bool)",
        "string" | "&string" => "(const char*)",
        _ if t.starts_with("array<") => "(const char*)",
        _ => "(double)",
    }
}

fn num_of(lhs: &str) -> String {
    lhs.trim_start_matches('%').split(':').next().unwrap_or("").trim().to_string()
}

pub fn compile_to_c_source(mir: &str) -> Result<String, String> {
    let mut out = String::from(
        "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <stdbool.h>\n#include <math.h>\n\n\
         static char* ml_concat(const char* a, const char* b) {\n\
             size_t la = strlen(a), lb = strlen(b);\n\
             char* r = (char*)malloc(la + lb + 1);\n\
             if (!r) return NULL;\n\
             memcpy(r, a, la); memcpy(r + la, b, lb + 1);\n\
             return r;\n\
         }\n\
         static char* char_at(const char* s, long long i) {\n\
             size_t n = strlen(s);\n\
             if (i < 0 || (size_t)i >= n) { fprintf(stderr, \"string index %lld out of bounds\\n\", i); exit(1); }\n\
             char* r = (char*)malloc(2);\n\
             if (!r) return NULL;\n\
             r[0] = s[i]; r[1] = '\\0';\n\
             return r;\n\
         }\n\
         static char* str_slice(const char* s, long long start, long long end) {\n\
             size_t n = strlen(s);\n\
             if (start < 0 || end < start || (size_t)end > n) { fprintf(stderr, \"string slice %lld..%lld out of bounds\\n\", start, end); exit(1); }\n\
             size_t len = (size_t)(end - start);\n\
             char* r = (char*)malloc(len + 1);\n\
             if (!r) return NULL;\n\
             memcpy(r, s + start, len); r[len] = '\\0';\n\
             return r;\n\
         }\n\
         static bool str_contains(const char* s, const char* needle) {\n\
             return strstr(s, needle) != NULL;\n\
         }\n\n",
    );

    // ---- 1) استخراج الدوال ----
    let mut funcs: Vec<(String, String, String, String)> = Vec::new(); // (name, ret, params, body)
    let chunks: Vec<&str> = mir.split("fn ").filter(|b| !b.trim().is_empty()).collect();
    for chunk in chunks.iter() {
        let chunk = *chunk;
        let first = chunk.lines().next().unwrap_or("").trim_start_matches("fn ").trim();
        let (name, rest) = first.split_once('(').unwrap_or((first, ""));
        let name = name.trim().to_string();
        let params = rest.split(')').next().unwrap_or("").trim().to_string();
        let after = rest.split(')').nth(1).unwrap_or("");
        let ret = after.split("->").nth(1).unwrap_or(after).split('{').next().unwrap_or("").trim().to_string();
        let ret = if ret.is_empty() { "i32".to_string() } else { ret.trim().to_string() };
        let body_start = chunk.find("block0:").unwrap_or(0);
        let body = &chunk[body_start + "block0:".len()..];
        funcs.push((name, ret, params, body.to_string()));
    }

    // ---- 1.5) تصريحات أمامية (الدوال التي تُستدعى قبل تعريفها) ----
    let mut defined: Vec<String> = Vec::new();
    let mut called: Vec<String> = Vec::new();
    for (fname, _ret, _params, fbody) in &funcs {
        defined.push(fname.clone());
        for line in fbody.lines() {
            let l = line.trim();
            if let Some(rest) = l.strip_prefix("call ") {
                if let Some(paren) = rest.find('(') {
                    let callee = rest[..paren].trim();
                    if callee != "print"
                        && callee != "len"
                        && callee != "pi"
                        && callee != "NEGATE"
                        && callee != "char_at"
                        && callee != "str_slice"
                        && callee != "str_contains"
                    {
                        if !defined.iter().any(|d| d == callee) {
                            if !called.iter().any(|c| c == callee) {
                                called.push(callee.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    let mut fwd = String::new();
    for c in &called {
        let ret = funcs.iter().find(|f| f.0 == *c).map(|f| f.1.clone()).unwrap_or("i64".to_string());
        let params = funcs.iter().find(|f| f.0 == *c).map(|f| f.2.clone()).unwrap_or_default();
        let c_params: Vec<String> = if params.is_empty() { Vec::new() } else {
            params.split(',').map(|p| {
                let p = p.trim();
                let (var, ty) = p.split_once(':').unwrap_or((p, "i32"));
                format!("{} {}", c_type(ty), var.trim().trim_start_matches('$'))
            }).collect()
        };
        let c_ret = match ret.as_str() { "f64" | "f32" => "double", "bool" => "_Bool", "string" => "const char*", _ => "long long" };
        fwd.push_str(&format!("{} {}({});\n", c_ret, c, c_params.join(", ")));
    }
    if !fwd.is_empty() {
        out.insert_str(out.len(), &format!("\n{}// forward declarations\n{}\n", "", fwd));
    }

    // ---- 2) توليد C لكل دالة ----
    for (name, ret, params, body) in &funcs {
        let mut lines: Vec<String> = Vec::new();
        let mut types: HashMap<String, String> = HashMap::new(); // %N / $var -> النوع
        let c_params: Vec<String> = if params.is_empty() {
            Vec::new()
        } else {
            params.split(',').map(|p| {
                let p = p.trim();
                let (var, ty) = p.split_once(':').unwrap_or((p, "i32"));
                let var = var.trim().trim_start_matches('$').to_string();
                types.insert(var.clone(), ty.trim().to_string());
                format!("{} {}", c_type(ty), var)
            }).collect()
        };
        for raw in body.lines() {
            let line = raw.trim();
            if line.is_empty() { continue; }
            // label: blockN:
            if let Some(lbl) = line.strip_suffix(':') {
                let lbl = lbl.trim();
                if lbl.starts_with("block") {
                    lines.push(format!("  {} :", lbl));
                    continue;
                }
            }
            // jump blockN;
            if let Some(j) = line.strip_prefix("jump ") {
                let j = j.trim_end_matches(';').trim();
                lines.push(format!("  goto {};", j));
                continue;
            }
            // branch %cond, blockA, blockB;
            if let Some(b) = line.strip_prefix("branch ") {
                let b = b.trim_end_matches(';').trim();
                let parts: Vec<&str> = b.split(',').collect();
                if parts.len() == 3 {
                    lines.push(format!("  if ({}) goto {}; else goto {};", translate_cond(parts[0].trim(), &types), parts[1].trim(), parts[2].trim()));
                }
                continue;
            }
            // return X;
            if let Some(lit) = line.strip_prefix("return ") {
                let lit = lit.trim_end_matches(';').trim();
                lines.push(format!("  return {};", translate_expr(lit, &types)));
                continue;
            }
            // let mut $name: type = expr;   /   let $name: type = expr;
            if let Some(rest) = line.strip_prefix("let ") {
                let rest = rest.trim_end_matches(';').trim();
                let (decl, expr) = rest.split_once('=').unwrap_or((rest, "0"));
                let decl = decl.trim().trim_start_matches("mut ").trim();
                let (var, ty) = decl.split_once(':').unwrap_or((decl, "f64"));
                let var = var.trim().trim_start_matches('$').to_string();
                let ty = ty.trim().to_string();
                types.insert(var.clone(), ty.clone());
                // مصفوفة: array<T> = %N (array) -> نسخ المصفوفة
                if ty.starts_with("array<") && expr.trim().starts_with('%') {
                    if let Some(lit) = find_array_literal(&lines, &var) {
                        let is_str = ty.contains("string");
                        let decl = if is_str { "const char*" } else { "long long" };
                        lines.push(format!("  {} {}[] = {{ {} }};", decl, var, lit));
                        continue;
                    }
                }
                // مصفوفة نصوص من لِيتَرال مباشر
                if ty.starts_with("array<string>") && expr.trim().starts_with("array<") {
                    if let Some(lit) = parse_array_literal(expr.trim()) {
                        lines.push(format!("  const char* {}[] = {{ {} }};", var, lit));
                        continue;
                    }
                }
                let val = translate_expr(expr.trim(), &types);
                if is_string_type(&ty) {
                    lines.push(format!("  const char* {} = {};", var, val));
                } else {
                    lines.push(format!("  {} {} = {};", c_type(&ty), var, val));
                }
                continue;
            }
            // %N: type = expr;   /   %N = expr;
            if let Some(rest) = line.strip_prefix('%') {
                let rest = rest.trim_end_matches(';').trim();
                let (lhs, expr) = rest.split_once('=').unwrap_or((rest, ""));
                let lhs = lhs.trim();
                let var_num = num_of(lhs);
                let ty = lhs.split(':').nth(1).map(|s| s.trim().to_string()).unwrap_or_else(|| "f64".to_string());
                let decl = format!("{} t{}", c_type(&ty), var_num);
                types.insert(var_num.clone(), ty.clone());
                let expr = expr.trim();
                // phi: %N: type = phi [v0 @block0, v1 @blockN];  -> v1 (آخر قيمة)
                if expr.starts_with("phi [") {
                    if let Some(comma) = expr.rfind(',') {
                        let last = &expr[comma + 1..];
                        let val = last.split('@').next().unwrap_or("").trim();
                        let val = val.trim_start_matches('%');
                        lines.push(format!("  {} = t{};", decl, val));
                        continue;
                    }
                }
                // array literal: array<i32> [1, 2, 3] / array<string> ["a", "b"]
                if expr.starts_with("array<") {
                    if let Some(lit) = parse_array_literal(expr) {
                        let is_str = ty.contains("string");
                        let decl = if is_str { format!("const char* t{}", var_num) } else { format!("long long t{}", var_num) };
                        lines.push(format!("  {}[] = {{ {} }};", decl, lit));
                        continue;
                    }
                }
                // call print(...)
                if expr.starts_with("call print(") {
                    let arg = expr.trim_start_matches("call print(").trim_end_matches(')').trim();
                    if arg.starts_with('"') && arg.ends_with('"') {
                        lines.push(format!("  printf(\"%s\\n\", {});", arg));
                    } else {
                        let at = translate_atom(arg, &types);
                        let key = arg.trim_start_matches('%').trim_start_matches('$').trim();
                        let arg_ty = types.get(key).cloned().unwrap_or_default();
                        if is_string_type(&arg_ty) {
                            lines.push(format!("  printf(\"%s\\n\", {});", at));
                        } else {
                            lines.push(format!("  printf(\"%g\\n\", (double){});", at));
                        }
                    }
                    continue;
                }
                // call pi() -> M_PI
                if expr.starts_with("NEGATE(") {
                    let inner = &expr[7..expr.len().saturating_sub(1)];
                    lines.push(format!("  {} = -{};", decl, translate_atom(inner, &types)));
                    continue;
                }
                // call pi() -> M_PI
                if expr.starts_with("call pi()") {
                    lines.push(format!("  {} = M_PI;", decl));
                    continue;
                }
                // call len($arr)
                if expr.starts_with("call len(") {
                    let arg = expr.trim_start_matches("call len(").trim_end_matches(')').trim();
                    let a = translate_atom(arg, &types);
                    lines.push(format!("  {} = (long long)(sizeof({}) / sizeof(({})[0]));", decl, a, a));
                    continue;
                }
                // call func(args)
                if expr.starts_with("call ") && expr.ends_with(')') {
                    let inner = &expr[5..];
                    let (fname, args) = inner.split_once('(')
                        .map(|(f, a)| (f.trim(), a.trim_end_matches(')').trim()))
                        .unwrap_or((inner, ""));
                    let cargs = translate_args(args, &types);
                    let call = format!("{}({})", fname, cargs);
                    lines.push(format!("  {} = {};", decl, call));
                    continue;
                }
                // index $arr, $i
                if let Some(idx) = expr.strip_prefix("index ") {
                    let parts: Vec<&str> = idx.splitn(2, ',').collect();
                    if parts.len() == 2 {
                        let arr = translate_atom(parts[0].trim(), &types);
                        let i = translate_atom(parts[1].trim(), &types);
                        if ty.contains("string") {
                            lines.push(format!("  {} = {}[{}];", decl, arr, i));
                        } else {
                            lines.push(format!("  {} = (double){}[{}];", decl, arr, i));
                        }
                        continue;
                    }
                }
                // convert X to type
                if let Some(pos) = expr.find(" to ") {
                    let x = expr[..pos].trim().trim_start_matches("convert ").trim();
                    let ty2 = expr[pos + 4..].trim();
                    lines.push(format!("  {} = {}{} ;", decl, cast_of(ty2), translate_atom(x, &types)));
                    continue;
                }
                // %N = expr;
                lines.push(format!("  {} = {};", decl, translate_expr(expr, &types)));
                continue;
            }
            // $name = %N;   (إسناد إلى متغير موجود — إسناد لا إعلان)
            if let Some(rest) = line.strip_prefix('$') {
                let rest = rest.trim_end_matches(';').trim();
                let (var, expr) = rest.split_once('=').unwrap_or((rest, "0"));
                let var = var.trim().trim_start_matches('$').to_string();
                let val = translate_expr(expr.trim(), &types);
                // إسناد (لا إعلان) — حتى للنصوص
                lines.push(format!("  {} = {};", var, val));
                continue;
            }
            // let $name: type = expr;  (إعلان أو إسناد إن كان معرّفاً سابقاً)
            if let Some(rest) = line.strip_prefix("let ") {
                let rest = rest.trim_end_matches(';').trim();
                let (decl, expr) = rest.split_once('=').unwrap_or((rest, "0"));
                let decl = decl.trim().trim_start_matches("mut ").trim();
                let (var, ty) = decl.split_once(':').unwrap_or((decl, "f64"));
                let var = var.trim().trim_start_matches('$').to_string();
                let ty = ty.trim().to_string();
                // إسناد (لا إعلان) إن كان المتغير معرّفاً سابقاً
                if types.contains_key(&var) {
                    let val = translate_expr(expr.trim(), &types);
                    lines.push(format!("  {} = {};", var, val));
                    continue;
                }
                types.insert(var.clone(), ty.clone());
                // مصفوفة: array<T> = %N (array) -> نسخ المصفوفة
                if ty.starts_with("array<") && expr.trim().starts_with('%') {
                    if let Some(lit) = find_array_literal(&lines, &var) {
                        let is_str = ty.contains("string");
                        let decl = if is_str { "const char*" } else { "long long" };
                        lines.push(format!("  {} {}[] = {{ {} }};", decl, var, lit));
                        continue;
                    }
                }
                // مصفوفة نصوص من لِيتَرال مباشر
                if ty.starts_with("array<string>") && expr.trim().starts_with("array<") {
                    if let Some(lit) = parse_array_literal(expr.trim()) {
                        lines.push(format!("  const char* {}[] = {{ {} }};", var, lit));
                        continue;
                    }
                }
                let val = translate_expr(expr.trim(), &types);
                if is_string_type(&ty) {
                    lines.push(format!("  const char* {} = {};", var, val));
                } else {
                    lines.push(format!("  {} {} = {};", c_type(&ty), var, val));
                }
                continue;
            }
        }
        let c_ret = match ret.as_str() {
            "f64" | "f32" => "double",
            "bool" => "_Bool",
            "string" => "const char*",
            _ => "long long",
        };
        out.push_str(&format!("{} {}({}) {{\n{}\n  return 0;\n}}\n\n", c_ret, name, c_params.join(", "), lines.join("\n")));
    }

    out.push_str("static void print(double v) { printf(\"%g\\n\", v); }\n\n");
    Ok(out)
}

// يستخرج نص المصفوفة من آخر تعريف tN[] في lines
fn find_array_literal(lines: &[String], _var: &str) -> Option<String> {
    for l in lines.iter().rev() {
        if let Some(brace) = l.find('{') {
            if let Some(close) = l.rfind('}') {
                if l.contains("[] = {") {
                    return Some(l[brace + 1..close].trim().to_string());
                }
            }
        }
    }
    None
}

fn parse_array_literal(expr: &str) -> Option<String> {
    let bracket = expr.find('[')?;
    let close = expr.rfind(']')?;
    let elems = &expr[bracket + 1..close];
    let vals: Vec<&str> = elems.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    Some(vals.join(", "))
}

fn translate_cond(expr: &str, types: &HashMap<String, String>) -> String {
    translate_expr(expr.trim(), types)
}

fn translate_args(args: &str, types: &HashMap<String, String>) -> String {
    args.split(',')
        .map(|a| translate_atom(a.trim(), types))
        .collect::<Vec<_>>()
        .join(", ")
}

fn translate_expr(expr: &str, types: &HashMap<String, String>) -> String {
    let ops = [
        ("MULTIPLY", "*"),
        ("DIVIDE", "/"),
        ("REMAINDER", "%"),
        ("SUBTRACT", "-"),
        ("ADD", "+"),
        ("LESSEQUAL", "<="),
        ("LESS", "<"),
        ("GREATER", ">"),
        ("EQUAL", "=="),
        ("NOTEQUAL", "!="),
        ("NOTEQUAL", "!="),
        ("NOT", "!="),
        ("MINUS", "-"),
        ("PLUS", "+"),
    ];
    let expr = expr.trim();
    for (op, c) in ops {
        if let Some(idx) = expr.find(op) {
            let left = expr[..idx].trim();
            let right = expr[idx + op.len()..].trim();
            let l = translate_atom(left, types);
            let r = translate_atom(right, types);
            if op == "ADD" {
                let l_str = is_string_expr(left, types);
                let r_str = is_string_expr(right, types);
                if l_str && r_str {
                    return format!("ml_concat({}, {})", l, r);
                }
            }
            return format!("{} {} {}", l, c, r);
        }
    }
    translate_atom(expr, types)
}

fn is_string_expr(atom: &str, types: &HashMap<String, String>) -> bool {
    let a = atom.trim();
    if a.starts_with('"') && a.ends_with('"') {
        return true;
    }
    let key = a.trim_start_matches('%').trim_start_matches('$').trim();
    types.get(key).map(|t| is_string_type(t)).unwrap_or(false)
}

fn translate_atom(atom: &str, types: &HashMap<String, String>) -> String {
    let atom = atom.trim();
    if let Some(num) = atom.strip_prefix('%') {
        let key = num.trim();
        if let Some(t) = types.get(key) {
            if is_string_type(t) {
                return format!("t{}", num);
            }
        }
        return format!("t{}", num);
    }
    if let Some(var) = atom.strip_prefix('$') {
        return var.to_string();
    }
    if atom.starts_with('"') && atom.ends_with('"') {
        return atom.to_string();
    }
    atom.to_string()
}

pub fn build_and_run_c(c_source: &str) -> Result<std::process::Output, String> {
    let dir = std::env::temp_dir();
    let c_path = dir.join("ml_native_test.c");
    let bin_path = dir.join("ml_native_test");
    std::fs::write(&c_path, c_source).map_err(|e| e.to_string())?;
    let status = Command::new("gcc")
        .arg(&c_path)
        .arg("-o")
        .arg(&bin_path)
        .status()
        .map_err(|e| format!("gcc failed: {e}"))?;
    if !status.success() {
        return Err("gcc compile failed".into());
    }
    Command::new(&bin_path).output().map_err(|e| e.to_string())
}