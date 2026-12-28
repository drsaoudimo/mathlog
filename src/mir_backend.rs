// Backend partagé MIR -> cible (C natif / JS web).
//
// Le MIR est stable (SSA + blocs + phi). On émet une seule fois le squelette de
// contrôle (blocs, jump, branch, return, phi) et on délègue à chaque backend
// uniquement la syntaxe : types, déclarations, expressions, print, tableaux.
// Ajouter une cible (wasm / Java / C#) = implémenter le trait `Backend`.

use std::collections::{HashMap, HashSet};

pub struct Func {
    pub name: String,
    pub ret: String,
    pub params: Vec<(String, String)>, // (nom, type)
    pub body: String,
}

fn parse_params(s: &str) -> Vec<(String, String)> {
    if s.trim().is_empty() {
        return Vec::new();
    }
    s.split(',')
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            let p = p.trim();
            match p.split_once(':') {
                Some((n, t)) => (
                    n.trim().trim_start_matches('$').to_string(),
                    t.trim().to_string(),
                ),
                None => (p.trim().trim_start_matches('$').to_string(), "i32".to_string()),
            }
        })
        .collect()
}

/// Découpe le MIR en fonctions (on ignore le synthétique `__module`).
pub fn parse_functions(mir: &str) -> Vec<Func> {
    let mut funcs: Vec<Func> = Vec::new();
    let mut cur: Option<Func> = None;
    for line in mir.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("fn ") {
            if let Some(f) = cur.take() {
                funcs.push(f);
            }
            let (head, _) = match rest.split_once('{') {
                Some((h, b)) => (h.trim(), b),
                None => (rest, ""),
            };
            let (name, inside) = head.split_once('(').unwrap_or((head, ""));
            let end = inside.find(')').unwrap_or(inside.len());
            let params_str = &inside[..end];
            let ret = inside[end + 1..].trim();
            let ret = ret.strip_prefix("->").unwrap_or(ret).trim();
            let ret = if ret.is_empty() { "i32".to_string() } else { ret.to_string() };
            cur = Some(Func {
                name: name.trim().to_string(),
                ret,
                params: parse_params(params_str),
                body: String::new(),
            });
        } else if let Some(f) = cur.as_mut() {
            f.body.push_str(line);
            f.body.push('\n');
        }
    }
    if let Some(mut f) = cur.take() {
        f.body = f.body.trim_end().trim_end_matches('}').to_string();
        funcs.push(f);
    }
    funcs
}

/// Découpe le corps d'une fonction en blocs `blockN:`.
pub fn split_blocks(body: &str) -> Vec<(String, Vec<String>)> {
    let mut blocks: Vec<(String, Vec<String>)> = Vec::new();
    let mut cur: Option<(String, Vec<String>)> = None;
    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(lbl) = line.strip_suffix(':') {
            if lbl.starts_with("block") {
                if let Some(c) = cur.take() {
                    blocks.push(c);
                }
                cur = Some((lbl.to_string(), Vec::new()));
                continue;
            }
        }
        match cur.as_mut() {
            Some((_, lines)) => lines.push(line.to_string()),
            None => cur = Some(("block0".to_string(), vec![line.to_string()])),
        }
    }
    if let Some(c) = cur {
        blocks.push(c);
    }
    blocks
}

/// Phi : `%2: bool = phi [false @block0, %4 @block1];`
/// Chaque prédécesseur affecte la valeur avant son saut : sémantique correcte
/// (l'ancien hack "prendre la dernière valeur" lisait une variable non initialisée).
pub fn analyze_phis(
    blocks: &[(String, Vec<String>)],
) -> (HashMap<String, Vec<(String, String, String)>>, HashSet<String>) {
    let mut map: HashMap<String, Vec<(String, String, String)>> = HashMap::new();
    let mut temps: HashSet<String> = HashSet::new();
    for (_bname, lines) in blocks {
        for line in lines {
            let rest = match line.strip_prefix('%') {
                Some(r) => r,
                None => continue,
            };
            let eq = match rest.find('=') {
                Some(e) => e,
                None => continue,
            };
            let lhs = rest[..eq].trim();
            let expr = rest[eq + 1..].trim();
            let (name, ty) = match lhs.split_once(':') {
                Some((n, t)) => (n.trim().to_string(), t.trim().to_string()),
                None => (lhs.to_string(), "f64".to_string()),
            };
            let phi = match expr.strip_prefix("phi [") {
                Some(p) => p.trim_end_matches(']').trim(),
                None => continue,
            };
            temps.insert(name.clone());
            for entry in phi.split(',') {
                let entry = entry.trim();
                if let Some((v, blk)) = entry.split_once('@') {
                    map.entry(blk.trim().to_string())
                        .or_default()
                        .push((name.clone(), ty.clone(), v.trim().to_string()));
                }
            }
        }
    }
    (map, temps)
}

/// Découpe une ligne MIR en (nom, type, expression, est_mut).
fn parse_mir_assign(line: &str) -> Option<(String, String, String, bool)> {
    if let Some(rest) = line.strip_prefix('%') {
        let rest = rest.trim_end_matches(';').trim();
        let (lhs, expr) = rest.split_once('=').unwrap_or((rest, ""));
        let lhs = lhs.trim();
        let (name, ty) = match lhs.split_once(':') {
            Some((n, t)) => (n.trim().to_string(), t.trim().to_string()),
            None => (lhs.to_string(), "f64".to_string()),
        };
        return Some((name, ty, expr.trim().to_string(), false));
    }
    if let Some(rest) = line.strip_prefix("let ") {
        let rest = rest.trim_end_matches(';').trim();
        let is_mut = rest.starts_with("mut ");
        let rest = rest.trim_start_matches("mut ").trim();
        let (lhs, expr) = rest.split_once('=').unwrap_or((rest, "0"));
        let lhs = lhs.trim();
        let (name, ty) = match lhs.split_once(':') {
            Some((n, t)) => (
                n.trim().trim_start_matches('$').to_string(),
                t.trim().to_string(),
            ),
            None => (
                lhs.trim().trim_start_matches('$').to_string(),
                "f64".to_string(),
            ),
        };
        return Some((name, ty, expr.trim().to_string(), is_mut));
    }
    None
}

/// Éléments d'un littéral de tableau : `array<i32> [1, 2, 3]` -> ["1","2","3"]
pub fn parse_array_elems(expr: &str) -> Option<Vec<String>> {
    let bracket = expr.find('[')?;
    let close = expr.rfind(']')?;
    let elems = &expr[bracket + 1..close];
    Some(
        elems
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
    )
}

/// Découpe les arguments d'un appel sur les virgules de premier niveau.
pub fn split_args(args: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut cur = String::new();
    for c in args.chars() {
        match quote {
            Some(q) => {
                cur.push(c);
                if c == '\\' {
                    // l'échappement suivant est copié tel quel
                    continue;
                }
                if c == q {
                    quote = None;
                }
                continue;
            }
            None => {}
        }
        match c {
            '"' => {
                quote = Some('"');
                cur.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

// ---------------------------------------------------------------------------
// Backend : seule la syntaxe change, la structure est commune
// ---------------------------------------------------------------------------

pub trait Backend {
    fn name(&self) -> &'static str;
    /// Includes / helpers (une fois par programme).
    fn prelude(&self) -> String;
    /// Signature de fonction + `{`.
    fn fn_head(&self, f: &Func) -> String;
    /// Ce qui précède le premier label (var block, while/switch, déclaratifs...).
    fn fn_open(&self, f: &Func, body: &str) -> String;
    /// Fin de fonction.
    fn fn_close(&self) -> String;
    fn label(&self, block: &str) -> String;
    fn jump(&self, block: &str) -> String;
    fn branch(&self, cond: &str, a: &str, b: &str) -> String;
    fn return_stmt(&self, expr: &str) -> String;
    fn decl(&self, ty: &str, name: &str, init: &str) -> String;
    fn assign(&self, name: &str, expr: &str) -> String;
    fn ident(&self, name: &str) -> String;
    fn atom(&self, atom: &str, vars: &HashMap<String, String>) -> String;
    fn is_str(&self, atom: &str, vars: &HashMap<String, String>) -> bool;
    fn concat(&self, l: &str, r: &str) -> String;
    /// None = fonction utilisateur -> appel direct.
    fn call(&self, name: &str, args: &str, vars: &HashMap<String, String>) -> Option<String>;
    fn index(&self, arr: &str, idx: &str, ty: &str) -> String;
    fn convert(&self, expr: &str, to: &str, vars: &HashMap<String, String>) -> String;
    fn negate(&self, x: &str) -> String;
    fn array_literal(&self, ty: &str, name: &str, elems: &[String]) -> Option<String>;
    fn copy_array(&self, ty: &str, name: &str, src: &str) -> Option<String>;
    /// JS pré-déclare toutes les variables (dispatch par switch), C non.
    fn predeclares(&self) -> bool {
        false
    }
    fn print_stmt(&self, arg: &str, vars: &HashMap<String, String>) -> String;
}

// ---------------------------------------------------------------------------
// C / natif (gcc)
// ---------------------------------------------------------------------------

fn c_type(t: &str) -> &'static str {
    match t.trim() {
        "string" | "&string" => "const char*",
        "f32" | "f64" | "float" | "double" | "f" => "double",
        "i8" | "i16" | "i32" | "i64" | "usize" | "isize" | "u8" | "u16" | "u32" | "u64" | "i"
        | "u" => "long long",
        "bool" => "_Bool",
        _ if t.starts_with("array<") => "const char*",
        _ => "double",
    }
}

fn c_ret(t: &str) -> &'static str {
    match t.trim() {
        "f64" | "f32" => "double",
        "bool" => "_Bool",
        "string" => "const char*",
        _ => "long long",
    }
}

fn c_cast(to: &str) -> &'static str {
    match to.trim() {
        "f32" | "f64" | "float" | "double" | "f" => "(double)",
        "i8" | "i16" | "i32" | "i64" | "usize" | "isize" | "u8" | "u16" | "u32" | "u64" | "i"
        | "u" => "(long long)",
        "bool" => "(bool)",
        _ => "(double)",
    }
}

fn is_string_type(t: &str) -> bool {
    let t = t.trim();
    t == "string" || t.starts_with("array<string") || t == "&string"
}

fn is_bool_type(atom: &str, vars: &HashMap<String, String>) -> bool {
    let key = atom.trim().trim_start_matches('%').trim_start_matches('$').trim();
    vars.get(key).map(|t| t.trim() == "bool").unwrap_or(false)
}

fn find_op(expr: &str, op: &str) -> Option<usize> {
    let mut start = 0;
    while let Some(idx) = expr[start..].find(op) {
        let i = start + idx;
        let before = expr[..i].chars().next_back().unwrap_or(' ');
        let after = expr[i + op.len()..].chars().next();
        let ok_before = !(before.is_alphanumeric() || before == '_');
        let ok_after = match after {
            None => true,
            Some(c) => !(c.is_alphanumeric() || c == '_'),
        };
        if ok_before && ok_after {
            return Some(i);
        }
        start = i + 1;
    }
    None
}

/// Opérateurs MIR, du plus long au plus court (NOTEQUAL ne doit pas être
/// coupé en NOT + EQUAL).
const OPS: [(&str, &str); 13] = [
    ("MULTIPLY", "*"),
    ("DIVIDE", "/"),
    ("REMAINDER", "%"),
    ("SUBTRACT", "-"),
    ("ADD", "+"),
    ("LESSEQUAL", "<="),
    ("LESS", "<"),
    ("GREATER", ">"),
    ("NOTEQUAL", "!="),
    ("EQUAL", "=="),
    ("NOT", "!="),
    ("MINUS", "-"),
    ("PLUS", "+"),
];

pub struct CBackend;

impl Backend for CBackend {
    fn name(&self) -> &'static str {
        "c"
    }

    fn prelude(&self) -> String {
        "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <stdbool.h>\n#include <math.h>\n\n\
         static char* ml_concat(const char* a, const char* b) {\n\
         \x20   size_t la = strlen(a), lb = strlen(b);\n\
         \x20   char* r = (char*)malloc(la + lb + 1);\n\
         \x20   if (!r) return NULL;\n\
         \x20   memcpy(r, a, la); memcpy(r + la, b, lb + 1);\n\
         \x20   return r;\n\
         \x20 }\n\n\
         static void print(double v) { if (v == (double)(long long)v && fabs(v) < 1e15) printf(\"%lld\\n\", (long long)v); else printf(\"%g\\n\", v); }

         /* format_hm: minutes depuis minuit -> \"HH:MM\" (comme l'interpréteur) */\n\
         static const char* format_hm(double minutes) {\n\
         \x20   long long m = (long long)minutes % 1440;\n\
         \x20   if (m < 0) m += 1440;\n\
         \x20   long long h = m / 60, mi = m % 60;\n\
         \x20   char* b = (char*)malloc(16);\n\
         \x20   if (!b) return \"\";\n\
         \x20   snprintf(b, 16, \"%02lld:%02lld\", h, mi);\n\
         \x20   return b;\n\
         \x20 }\n\n"
            .to_string()
    }

    fn fn_head(&self, f: &Func) -> String {
        let params: Vec<String> = f
            .params
            .iter()
            .map(|(n, t)| format!("{} {}", c_type(t), n))
            .collect();
        format!("{} {}({}) {{\n", c_ret(&f.ret), f.name, params.join(", "))
    }

    fn fn_open(&self, _f: &Func, _body: &str) -> String {
        String::new()
    }

    fn fn_close(&self) -> String {
        "  return 0;\n}\n\n".to_string()
    }

    fn label(&self, block: &str) -> String {
        format!("{}:\n", block)
    }

    fn jump(&self, block: &str) -> String {
        format!("  goto {};\n", block)
    }

    fn branch(&self, cond: &str, a: &str, b: &str) -> String {
        format!("  if ({}) goto {}; else goto {};\n", cond, a, b)
    }

    fn return_stmt(&self, expr: &str) -> String {
        format!("  return {};\n", expr)
    }

    fn ident(&self, name: &str) -> String {
        if name.chars().all(|c| c.is_ascii_digit()) {
            format!("t{}", name)
        } else {
            name.to_string()
        }
    }

    fn decl(&self, ty: &str, name: &str, init: &str) -> String {
        let n = self.ident(name);
        if is_string_type(ty) {
            format!("  const char* {} = {};\n", n, init)
        } else {
            format!("  {} {} = {};\n", c_type(ty), n, init)
        }
    }

    fn assign(&self, name: &str, expr: &str) -> String {
        format!("  {} = {};\n", self.ident(name), expr)
    }

    fn atom(&self, atom: &str, vars: &HashMap<String, String>) -> String {
        let atom = atom.trim();
        if let Some(num) = atom.strip_prefix('%') {
            let key = num.trim();
            if let Some(t) = vars.get(key) {
                if is_string_type(t) {
                    return self.ident(key);
                }
            }
            return self.ident(key);
        }
        if let Some(var) = atom.strip_prefix('$') {
            return var.trim().to_string();
        }
        atom.to_string()
    }

    fn is_str(&self, atom: &str, vars: &HashMap<String, String>) -> bool {
        let a = atom.trim();
        if a.starts_with('"') && a.ends_with('"') {
            return true;
        }
        let key = a.trim_start_matches('%').trim_start_matches('$').trim();
        vars.get(key).map(|t| is_string_type(t)).unwrap_or(false)
    }

    fn concat(&self, l: &str, r: &str) -> String {
        format!("ml_concat({}, {})", l, r)
    }

    fn call(&self, name: &str, args: &str, _vars: &HashMap<String, String>) -> Option<String> {
        match name {
            "len" => {
                let a = self.atom(args.trim(), _vars);
                Some(format!("(long long)(sizeof({}) / sizeof(({})[0]))", a, a))
            }
            "pi" => Some("M_PI".to_string()),
            "format_hm" => Some(format!("format_hm({})", args.trim())),
            _ => None,
        }
    }

    fn index(&self, arr: &str, idx: &str, ty: &str) -> String {
        if ty.contains("string") {
            format!("{}[{}]", arr, idx)
        } else {
            format!("(double){}[{}]", arr, idx)
        }
    }

    fn convert(&self, expr: &str, to: &str, _vars: &HashMap<String, String>) -> String {
        format!("{}{}", c_cast(to), expr)
    }

    fn negate(&self, x: &str) -> String {
        format!("-{}", x)
    }

    fn array_literal(&self, ty: &str, name: &str, elems: &[String]) -> Option<String> {
        let is_str = ty.contains("string");
        let decl = if is_str { "const char*" } else { "long long" };
        Some(format!(
            "  {} {}[] = {{ {} }};\n",
            decl,
            self.ident(name),
            elems.join(", ")
        ))
    }

    fn copy_array(&self, _ty: &str, name: &str, src: &str) -> Option<String> {
        Some(format!(
            "  memcpy({}, {}, sizeof {});\n",
            self.ident(name),
            self.ident(src),
            self.ident(name)
        ))
    }

    fn print_stmt(&self, arg: &str, vars: &HashMap<String, String>) -> String {
        let a = translate_expr(arg, vars, self);
        if self.is_str(arg, vars) {
            format!("  printf(\"%s\\n\", {});\n", a)
        } else if is_bool_type(arg, vars) {
            format!("  printf(\"%s\\n\", ({}) ? \"true\" : \"false\");\n", a)
        } else {
            format!("  print({});\n", a)
        }
    }
}

// ---------------------------------------------------------------------------
// JS / navigateur + Node
// ---------------------------------------------------------------------------

pub struct JsBackend;

const JS_PRELUDE: &str = r#"function ml_g(v) {
  if (typeof v === "string") return v;
  if (typeof v === "boolean") return v ? "true" : "false";
  if (!isFinite(v)) return String(v);
  if (Object.is(v, -0)) v = 0;
  /* entiers : notation décimale simple (comme l'interpréteur et le backend C) */
  if (Number.isInteger(v) && Math.abs(v) < 1e15) return String(v);
  var abs = Math.abs(v);
  if (abs !== 0 && (abs >= 1e6 || abs < 1e-4)) {
    var exp = Math.floor(Math.log10(abs));
    var mant = Number((v / Math.pow(10, exp)).toFixed(5));
    if (mant >= 10) { mant = mant / 10; exp++; }
    var s = mant + "e" + (exp >= 0 ? "+" : "-") + String(Math.abs(exp)).padStart(2, "0");
    return s.replace(/\.0+e/, "e");
  }
  var r = Number(v.toPrecision(6)).toString();
  if (r.indexOf(".") >= 0) r = r.replace(/0+$/, "").replace(/\.$/, "");
  return r;
}
function ml_out(s) {
  if (typeof process !== "undefined" && process.stdout) { process.stdout.write(s + "\n"); }
  else { var el = document.getElementById("out"); if (el) { el.textContent += s + "\n"; } else { console.log(s); } }
}
function ml_print(v) {
  if (typeof v === "boolean") { ml_out(v ? "true" : "false"); return; }
  ml_out(typeof v === "string" ? v : ml_g(v));
}
/* builtins mathématiques (le backend C s'appuie sur math.h) */
var cos = Math.cos, sin = Math.sin, tan = Math.tan, acos = Math.acos, asin = Math.asin,
    atan = Math.atan, atan2 = Math.atan2, sqrt = Math.sqrt, pow = Math.pow,
    floor = Math.floor, ceil = Math.ceil, round = Math.round, abs = Math.abs,
    exp = Math.exp, log = Math.log, log2 = Math.log2, log10 = Math.log10,
    min = Math.min, max = Math.max;
function fmod(a, b) { return a % b; }
function ml_concat(a, b) { return String(a) + String(b); }
function format_hm(minutes) {
  var m = Math.floor(minutes) % 1440;
  if (m < 0) m += 1440;
  var h = Math.floor(m / 60), mi = m % 60;
  function p2(n) { return (n < 10 ? "0" : "") + n; }
  return p2(h) + ":" + p2(mi);
}
"#;

impl Backend for JsBackend {
    fn name(&self) -> &'static str {
        "js"
    }

    fn predeclares(&self) -> bool {
        true
    }

    fn prelude(&self) -> String {
        JS_PRELUDE.to_string()
    }

    fn fn_head(&self, f: &Func) -> String {
        let params: Vec<String> = f.params.iter().map(|(n, _)| n.clone()).collect();
        format!("function {}({}) {{\n", f.name, params.join(", "))
    }

    fn fn_open(&self, f: &Func, body: &str) -> String {
        let mut names: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for (n, _) in &f.params {
            seen.insert(n.clone()); // les paramètres sont déjà définis par la signature
        }
        for line in body.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix('%') {
                if let Some(eq) = rest.find('=') {
                    let lhs = rest[..eq].trim();
                    let n = lhs.split(':').next().unwrap_or("").trim().to_string();
                    let id = self.ident(&n);
                    if seen.insert(id.clone()) {
                        names.push(id);
                    }
                }
            } else if let Some(rest) = line.strip_prefix("let ") {
                let rest2 = rest.trim_start_matches("mut ").trim();
                let lhs = rest2.split_once('=').map(|(l, _)| l).unwrap_or(rest2);
                let n = lhs
                    .split(':')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_start_matches('$')
                    .to_string();
                let id = self.ident(&n);
                if seen.insert(id.clone()) {
                    names.push(id);
                }
            } else if let Some(rest) = line.strip_prefix('$') {
                let lhs = rest.split_once('=').map(|(l, _)| l).unwrap_or(rest);
                let n = lhs.trim().trim_start_matches('$').to_string();
                let id = self.ident(&n);
                if seen.insert(id.clone()) {
                    names.push(id);
                }
            }
        }
        let mut s = String::new();
        s.push_str("  var block = 0;\n");
        if !names.is_empty() {
            s.push_str(&format!("  var {} = undefined;\n", names.join(", ")));
        }
        s.push_str("  while (true) {\n    switch (block) {\n");
        s
    }

    fn fn_close(&self) -> String {
        "      default: return 0;\n    }\n  }\n}\n".to_string()
    }

    fn label(&self, block: &str) -> String {
        let n = block.strip_prefix("block").unwrap_or(block);
        format!("      case {}:", n)
    }

    fn jump(&self, block: &str) -> String {
        let n = block.strip_prefix("block").unwrap_or(block);
        format!("      block = {}; continue;\n", n)
    }

    fn branch(&self, cond: &str, a: &str, b: &str) -> String {
        let an = a.strip_prefix("block").unwrap_or(a);
        let bn = b.strip_prefix("block").unwrap_or(b);
        format!("      block = ({}) ? {} : {}; continue;\n", cond, an, bn)
    }

    fn return_stmt(&self, expr: &str) -> String {
        format!("      return {};\n", expr)
    }

    fn ident(&self, name: &str) -> String {
        if name.chars().all(|c| c.is_ascii_digit()) {
            format!("t{}", name)
        } else {
            name.to_string()
        }
    }

    fn decl(&self, _ty: &str, name: &str, init: &str) -> String {
        format!("  var {} = {};\n", self.ident(name), init)
    }

    fn assign(&self, name: &str, expr: &str) -> String {
        format!("  {} = {};\n", self.ident(name), expr)
    }

    fn atom(&self, atom: &str, _vars: &HashMap<String, String>) -> String {
        let atom = atom.trim();
        if let Some(num) = atom.strip_prefix('%') {
            return self.ident(num.trim());
        }
        if let Some(var) = atom.strip_prefix('$') {
            return var.trim().to_string();
        }
        atom.to_string()
    }

    fn is_str(&self, atom: &str, _vars: &HashMap<String, String>) -> bool {
        let a = atom.trim();
        a.starts_with('"') && a.ends_with('"')
    }

    fn concat(&self, l: &str, r: &str) -> String {
        format!("ml_concat({}, {})", l, r)
    }

    fn call(&self, name: &str, args: &str, _vars: &HashMap<String, String>) -> Option<String> {
        match name {
            "len" => Some(format!("{}.length", args.trim())),
            "pi" => Some("Math.PI".to_string()),
            "format_hm" => Some(format!("format_hm({})", args.trim())),
            _ => None,
        }
    }

    fn index(&self, arr: &str, idx: &str, _ty: &str) -> String {
        format!("{}[{}]", arr, idx)
    }

    fn convert(&self, expr: &str, to: &str, _vars: &HashMap<String, String>) -> String {
        match to.trim() {
            "bool" => format!("!!{}", expr),
            "f64" | "f32" | "float" | "double" | "f" => expr.to_string(),
            "i8" | "i16" | "i32" | "i64" | "usize" | "isize" | "u8" | "u16" | "u32" | "u64"
            | "i" | "u" => format!("Math.trunc({})", expr),
            _ => expr.to_string(),
        }
    }

    fn negate(&self, x: &str) -> String {
        format!("-{}", x)
    }

    fn array_literal(&self, _ty: &str, name: &str, elems: &[String]) -> Option<String> {
        Some(format!(
            "  var {} = [{}];\n",
            self.ident(name),
            elems.join(", ")
        ))
    }

    fn copy_array(&self, _ty: &str, name: &str, src: &str) -> Option<String> {
        Some(format!("  {} = {};\n", self.ident(name), self.ident(src)))
    }

    fn print_stmt(&self, arg: &str, vars: &HashMap<String, String>) -> String {
        let a = translate_expr(arg, vars, self);
        format!("  ml_print({});\n", a)
    }
}

// ---------------------------------------------------------------------------
// Expressions (partagées, délèguées au backend)
// ---------------------------------------------------------------------------

fn translate_atom(atom: &str, vars: &HashMap<String, String>, b: &dyn Backend) -> String {
    let atom = atom.trim();
    if let Some(num) = atom.strip_prefix('%') {
        let key = num.trim();
        if let Some(t) = vars.get(key) {
            if is_string_type(t) {
                return b.ident(key);
            }
        }
        return b.ident(key);
    }
    if let Some(var) = atom.strip_prefix('$') {
        return var.trim().to_string();
    }
    atom.to_string()
}

fn translate_args(args: &str, vars: &HashMap<String, String>, b: &dyn Backend) -> String {
    split_args(args)
        .iter()
        .map(|a| translate_expr(a, vars, b))
        .collect::<Vec<_>>()
        .join(", ")
}

fn translate_expr(expr: &str, vars: &HashMap<String, String>, b: &dyn Backend) -> String {
    let e = expr.trim();
    // NEGATE(x) — négation (MIR peut l'écrire sans le préfixe call)
    if let Some(inner) = e.strip_prefix("NEGATE(") {
        if let Some(inner) = inner.strip_suffix(')') {
            return b.negate(&translate_expr(inner, vars, b));
        }
    }
    // convert X to T
    if let Some(rest) = e.strip_prefix("convert ") {
        if let Some(pos) = rest.find(" to ") {
            let x = rest[..pos].trim();
            let to = rest[pos + 4..].trim();
            return b.convert(&translate_atom(x, vars, b), to, vars);
        }
    }
    // call f(args)
    if let Some(rest) = e.strip_prefix("call ") {
        if let Some(paren) = rest.find('(') {
            let fname = rest[..paren].trim();
            let args = rest[paren + 1..].trim_end_matches(')').trim();
            let args_t = translate_args(args, vars, b);
            if let Some(r) = b.call(fname, &args_t, vars) {
                return r;
            }
            return format!("{}({})", fname, args_t);
        }
    }
    // index arr, i
    if let Some(idx) = e.strip_prefix("index ") {
        let parts: Vec<&str> = idx.splitn(2, ',').collect();
        if parts.len() == 2 {
            let arr_atom = parts[0].trim();
            let i = translate_atom(parts[1].trim(), vars, b);
            let arr = translate_atom(arr_atom, vars, b);
            let ty = vars
                .get(arr_atom.trim_start_matches('%').trim_start_matches('$').trim())
                .cloned()
                .unwrap_or_default();
            return b.index(&arr, &i, &ty);
        }
    }
    // opérateurs (long -> court, bornes de mot)
    let mut order: Vec<(&str, &str)> = OPS.to_vec();
    order.sort_by(|a, b2| b2.0.len().cmp(&a.0.len()));
    for (op, c) in order {
        if let Some(i) = find_op(e, op) {
            let l_atom = &e[..i].trim();
            let r_atom = &e[i + op.len()..].trim();
            let l = translate_atom(l_atom, vars, b);
            let r = translate_atom(r_atom, vars, b);
            if op == "ADD" && b.is_str(l_atom, vars) && b.is_str(r_atom, vars) {
                return b.concat(&l, &r);
            }
            let _ = c;
            return if op == "ADD" {
                format!("{} + {}", l, r)
            } else {
                format!("{} {} {}", l, c, r)
            };
        }
    }
    translate_atom(e, vars, b)
}

// ---------------------------------------------------------------------------
// Émission complète
// ---------------------------------------------------------------------------

pub fn emit(mir: &str, b: &dyn Backend) -> String {
    let funcs = parse_functions(mir);
    let mut out = String::new();
    out.push_str(&b.prelude());
    for f in &funcs {
        if f.name == "__module" {
            continue;
        }
        let blocks = split_blocks(&f.body);
        let (phi_map, _temps) = analyze_phis(&blocks);
        let mut vars: HashMap<String, String> = f
            .params
            .iter()
            .map(|(n, t)| (n.clone(), t.clone()))
            .collect();
        let mut declared: HashSet<String> = vars.keys().cloned().collect();
        let mut mutable: HashSet<String> = HashSet::new();
        // littéraux de tableaux connus (pour copier sans réifier le temp)
        let mut array_literals: HashMap<String, Vec<String>> = HashMap::new();

        out.push_str(&b.fn_head(f));
        out.push_str(&b.fn_open(f, &f.body));
        for (bname, lines) in &blocks {
            out.push_str(&b.label(bname));
            // phi : chaque prédécesseur affecte avant son saut
            if let Some(items) = phi_map.get(bname) {
                for (n, ty, v) in items {
                    let e = translate_expr(v, &vars, b);
                    if b.predeclares() || declared.contains(n) {
                        out.push_str(&b.assign(n, &e));
                    } else {
                        // le temp du phi n'a pas encore été déclaré (ex. `false`)
                        out.push_str(&b.decl(ty, n, &e));
                        declared.insert(n.clone());
                        vars.insert(n.clone(), ty.clone());
                    }
                }
            }
            for line in lines {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Some(j) = line.strip_prefix("jump ") {
                    out.push_str(&b.jump(j.trim_end_matches(';').trim()));
                    continue;
                }
                if let Some(br) = line.strip_prefix("branch ") {
                    let parts: Vec<&str> = br.trim_end_matches(';').split(',').collect();
                    if parts.len() == 3 {
                        let c = translate_expr(parts[0].trim(), &vars, b);
                        out.push_str(&b.branch(&c, parts[1].trim(), parts[2].trim()));
                    }
                    continue;
                }
                if let Some(r) = line.strip_prefix("return ") {
                    let e = translate_expr(r.trim_end_matches(';').trim(), &vars, b);
                    out.push_str(&b.return_stmt(&e));
                    continue;
                }
                if let Some(rest) = line.strip_prefix('$') {
                    // $x = expr;  (énoncé d'affectation)
                    let rest = rest.trim_end_matches(';').trim();
                    let (lhs, expr) = rest.split_once('=').unwrap_or((rest, "0"));
                    let name = lhs.trim().trim_start_matches('$').to_string();
                    let e = translate_expr(expr.trim(), &vars, b);
                    out.push_str(&b.assign(&name, &e));
                    continue;
                }
                let (name, ty, expr, is_mut) = match parse_mir_assign(line) {
                    Some(x) => x,
                    None => continue,
                };
                // la ligne phi est matérialisée par les prédécesseurs (phi_map)
                if expr.starts_with("phi [") {
                    continue;
                }
                if expr.starts_with("call print(") {
                    let arg = expr
                        .trim_start_matches("call print(")
                        .trim_end_matches(')')
                        .trim();
                    out.push_str(&b.print_stmt(arg, &vars));
                    continue;
                }
                if ty.starts_with("array<") {
                    if let Some(elems) = parse_array_elems(&expr) {
                        if let Some(l) = b.array_literal(&ty, &name, &elems) {
                            out.push_str(&l);
                            vars.insert(name.clone(), ty.clone());
                            declared.insert(name.clone());
                            array_literals.insert(name.clone(), elems);
                            continue;
                        }
                    }
                    if expr.starts_with('%') {
                        let src = expr.trim_start_matches('%').trim();
                        // copie depuis un littéral : ré-déclarer avec les mêmes éléments
                        if let Some(elems) = array_literals.get(src).cloned() {
                            if let Some(l) = b.array_literal(&ty, &name, &elems) {
                                out.push_str(&l);
                                vars.insert(name.clone(), ty.clone());
                                declared.insert(name.clone());
                                array_literals.insert(name.clone(), elems);
                                continue;
                            }
                        }
                        if let Some(l) = b.copy_array(&ty, &name, src) {
                            out.push_str(&l);
                            vars.insert(name.clone(), ty.clone());
                            declared.insert(name.clone());
                            continue;
                        }
                    }
                }
                if declared.contains(&name) && (mutable.contains(&name) || is_mut) {
                    let e = translate_expr(&expr, &vars, b);
                    out.push_str(&b.assign(&name, &e));
                } else {
                    let e = translate_expr(&expr, &vars, b);
                    out.push_str(&b.decl(&ty, &name, &e));
                    declared.insert(name.clone());
                    if is_mut {
                        mutable.insert(name.clone());
                    }
                    vars.insert(name.clone(), ty.clone());
                }
            }
        }
        out.push_str(&b.fn_close());
    }
    out
}

pub fn emit_c(mir: &str) -> String {
    emit(mir, &CBackend)
}

pub fn emit_js(mir: &str) -> String {
    let mut s = String::from("// Mathlog -> JavaScript (généré depuis le MIR)\n");
    s.push_str(&emit(mir, &JsBackend));
    s.push_str(
        "\nif (typeof module !== \"undefined\" && module.exports) {\n  module.exports = { main: (typeof main === \"function\") ? main : null };\n}\n",
    );
    s.push_str("function ml_main() { if (typeof main === 'function') { main(); } }\nml_main();\n");
    s
}

// ---------------------------------------------------------------------------
// Exécution : MIR -> cible -> binaire
// ---------------------------------------------------------------------------

pub fn build_and_run_c(c_source: &str) -> Result<String, String> {
    let dir = std::env::temp_dir();
    let c_path = dir.join("ml_native_test.c");
    let bin_path = dir.join("ml_native_test");
    std::fs::write(&c_path, c_source).map_err(|e| e.to_string())?;
    let status = std::process::Command::new("gcc")
        .arg(&c_path)
        .arg("-o")
        .arg(&bin_path)
        .arg("-lm")
        .status()
        .map_err(|e| format!("gcc failed: {e}"))?;
    if !status.success() {
        return Err("gcc compile failed".into());
    }
    let out = std::process::Command::new(&bin_path)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

pub fn build_and_run_js(js_source: &str) -> Result<String, String> {
    let dir = std::env::temp_dir();
    let js_path = dir.join("ml_native_test.js");
    std::fs::write(&js_path, js_source).map_err(|e| e.to_string())?;
    let out = std::process::Command::new("node")
        .arg(&js_path)
        .output()
        .map_err(|e| format!("node failed: {e}"))?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

/// Compile+exécute une source Mathlog via la cible JS (Node).
pub fn run_js_mir(mir: &str) -> Result<String, String> {
    build_and_run_js(&emit_js(mir))
}

/// Compile+exécute une source Mathlog via une cible ("c" = C/gcc, "js" = Node).
/// C'est le point d'entrée partagé pour `mlc build --target`.
pub fn run_source_target(source: &str, target: &str) -> Result<String, String> {
    let mir = crate::mir_of_source(source).map_err(|e| crate::format_diagnostic(source, &e))?;
    match target {
        "js" => build_and_run_js(&emit_js(&mir)),
        "c" | "native" => build_and_run_c(&emit_c(&mir)),
        other => Err(format!("cible inconnue: {other} (attendu: c ou js)")),
    }
}