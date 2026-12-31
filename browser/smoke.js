#!/usr/bin/env node
// Runtime smoke test for the generated graphical browser.  The DOM below is a
// small Host fake; all HTML parsing and JSSubset execution under test are the
// functions generated from browser/*.mlog.
"use strict";
const assert = require("assert");
const fs = require("fs");
const vm = require("vm");

const appPath = process.argv[2];
if (!appPath) {
  console.error("usage: node browser/smoke.js browser/dist/app.js");
  process.exit(2);
}

const elements = {
  page: { innerHTML: "", textContent: "" },
  output: { textContent: "0", value: "" },
  increment: { textContent: "Increment", value: "" },
  field: { textContent: "", value: "" },
  out: { textContent: "" },
  "browser-status": { textContent: "" }
};
const alerts = [];
const context = {
  document: { getElementById(id) { return elements[id] || null; } },
  console,
  alert(text) { alerts.push(String(text)); }
};
vm.createContext(context);
vm.runInContext(fs.readFileSync(appPath, "utf8"), context, { filename: appPath });

function raw(expression) {
  return vm.runInContext(expression, context);
}
function call(expression) {
  const value = raw(expression);
  if (typeof value === "string" && value.startsWith("E:")) {
    throw new Error(value);
  }
  return value;
}
function run(source) {
  return call("browser_run(" + JSON.stringify(source) + ")");
}

call("browser_boot()");
assert(elements.page.innerHTML.includes("Mathlog graphical browser"), "sample page was not rendered");
assert(!elements.page.innerHTML.includes("<script"), "script element leaked into rendered page");
call('browser_dispatch("increment", "click")');
call('browser_dispatch("increment", "click")');
assert.strictEqual(elements.output.textContent, "2", "click handler did not update output twice");

run('function add(a, b) { return a + b; } var result = add(2, 4); document.getElementById("output").textContent = String(result);');
assert.strictEqual(elements.output.textContent, "6", "function/variable subset failed");

run('document.getElementById("field").value = "abc";');
run('document.getElementById("output").textContent = document.getElementById("field").value;');
assert.strictEqual(elements.output.textContent, "abc", "DOM value read/write failed");

run('function namedHandler() { document.getElementById("output").textContent = "named"; } document.getElementById("increment").addEventListener("click", namedHandler);');
call('browser_dispatch("increment", "click")');
assert.strictEqual(elements.output.textContent, "named", "named event handler failed");
run('document.getElementById("field").addEventListener("input", function() { document.getElementById("output").textContent = document.getElementById("field").value; });');
elements.field.value = "typed";
call('browser_dispatch("field", "input")');
assert.strictEqual(elements.output.textContent, "typed", "input event failed");

run('alert("hello");');
assert.deepStrictEqual(alerts, ["hello"], "alert did not cross the Host boundary");
run('document.getElementById("output").innerHTML = "<script>alert(1)</script><b onclick=\\"alert(2)\\">ok</b>";');
assert(!elements.output.innerHTML.includes("<script"), "innerHTML script was not sanitized");
assert(!elements.output.innerHTML.includes("onclick"), "innerHTML event attribute was not sanitized");

const second = '<h1>Second</h1><p onclick="alert(\'bad\')">safe</p>' +
  '<script>var custom = "custom"; document.getElementById("output").textContent = custom;</script>';
call("browser_open(" + JSON.stringify(second) + ', "https://example.test/second")');
assert(!elements.page.innerHTML.includes("<script"), "custom script was not removed");
assert(!elements.page.innerHTML.includes("onclick"), "inline event handler was not removed");
assert.strictEqual(elements.output.textContent, "custom", "custom script did not execute");

call("browser_back()");
assert.strictEqual(call("browser_current_url()"), "about:blank", "back history failed");
call("browser_forward()");
assert.strictEqual(call("browser_current_url()"), "https://example.test/second", "forward history failed");
call("browser_reload()");

// Exercise comments and the new control-flow statements through the same HTML
// extraction and browser entry points used by the graphical shell.
const controlPage = `<output id="output">0</output><script>
function countTo(target) {
  var n = 0;
  while (n < target) { n = n + 1; }
  return n;
}
var count = 0; // a line comment
/* a block comment */
if (count == 0) { count = 1; } else { count = 99; }
if (false) { count = 100; } else if (count == 1) { count = count + 1; } else { count = 100; }
count = countTo(4);
var marker = "// not a comment"; /* markers in strings stay intact */
if (marker == "// not a comment") {
  document.getElementById("output").textContent = String(count) + ":" + marker;
} else {
  document.getElementById("output").textContent = "wrong branch";
}
</script>`;
call("browser_open(" + JSON.stringify(controlPage) + ', "https://example.test/control")');
assert.strictEqual(elements.output.textContent, "4:// not a comment", "comments, if/else, or while failed");

const loopError = raw('js_exec("while (true) { }", "")');
assert.strictEqual(loopError, "E:loop iteration limit exceeded", "infinite loops must hit the iteration limit");

run('var sum = 0; for (var i = 0; i < 5; i = i + 1) { sum = sum + i; } document.getElementById("output").textContent = String(sum);');
assert.strictEqual(elements.output.textContent, "10", "for loop with i = i + 1 failed");

run('var c = 0; for (var k = 0; k < 3; k++) { c = c + 1; } document.getElementById("output").textContent = String(c);');
assert.strictEqual(elements.output.textContent, "3", "for loop with ++ update failed");

run('var f = 0; for (var z = 0; z < 10; z += 3) { f = f + 1; } document.getElementById("output").textContent = String(f);');
assert.strictEqual(elements.output.textContent, "4", "for loop with += update failed");

console.log("ok graphical browser: DOM, JS subset, comments, control flow, functions, events, sanitizing, and history");
