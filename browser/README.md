# Mathlog Graphical Browser

This is the active **graphical browser** for the Mathlog repository. It renders
HTML in an ordinary browser and executes a deliberately bounded JavaScript
subset. The HTML parser, script extractor, JavaScript-subset interpreter,
DOM operations, event handlers, and back/forward state are written in
**Mathlog**.

The previous native text browser is no longer the build or run interface.
`browser/mathlog_browser.mlog` and its old integration test remain only as a
regression reference for that foundation; `browser/build.sh` does not build or
rely on the text interface.

## Requirements

- Rust/Cargo (the crate declares Rust 1.75 or newer) to build `mlc`.
- A modern browser with JavaScript enabled.
- Node.js for the generated-JavaScript smoke test (the build skips that test
  with a warning if Node is unavailable).
- Network access for remote pages loaded with the address bar. Direct loading
  first and then falls back to the optional development proxy; CORS can still
  prevent direct loading. The bundled sample works without a network request.

## Build

From the repository root:

```sh
./browser/build.sh
```

The build checks the Mathlog source, compiles it to JavaScript, copies the
graphical shell, and runs `browser/smoke.js` and `browser/ui_smoke.js` when Node
is available. The deliverable is:

```text
browser/dist/index.html
browser/dist/app.js
```

Both files are generated artifacts and are ignored by Git. To serve them
locally:

```sh
python3 browser/serve.py --directory browser/dist --port 8080
# Open http://localhost:8080/
```

`browser/serve.py` is the development/preview server. It serves the generated
files and provides a same-origin `/api/fetch` proxy for **loopback URLs by
default**. This is needed because a browser outside the sandbox cannot fetch
`127.0.0.1`/`localhost` directly. Remote Internet URLs are requested directly
first; if the browser cannot fetch them because of CORS or another network
failure, the UI tries the same-origin proxy. A real HTTP error response is
reported without trying the proxy again.

Remote proxying is **opt-in** and is intended only for a local development
preview:

```sh
python3 browser/serve.py --directory browser/dist --port 8080 --allow-remote
```

Without `--allow-remote`, remote proxy requests receive 403. With the flag,
the proxy can fetch remote HTTP(S) URLs, but this does **not** make every site
compatible: the Mathlog HTML/JS subset, destination availability, and network
policy still apply. The proxy rejects URL credentials, has a 20-second timeout
and an 8 MiB response limit. Do not expose it as a production Internet proxy.

The sample page includes an **Increment** button. Clicking it executes a
registered `click` handler through Mathlog and updates the page output.

## Graphical interface

- Back, Forward, Reload, address bar, Go, and Sample controls.
- A rendered HTML viewport (`#page`).
- A JavaScript-subset editor and **Run through Mathlog** button.
- Status/output areas for errors and Mathlog `print` output.
- Click, input, and submit events from elements in the rendered page are
  delegated to the Mathlog event dispatcher.

The small inline script in `browser/index.html` is only the Host UI bridge:
it fetches URLs and delegates DOM events. It does not contain a second HTML or
JavaScript interpreter. `fetch` tries the destination directly first and uses
`/api/fetch` for loopback URLs or as a fallback for remote network/CORS failures.

## JavaScript subset

The supported language is intentionally small; it is **not full JavaScript**.

- `var`, `let`, and `const` declarations, one initialized declarator per
  statement (a declaration without an initializer creates `undefined`).
- Assignment to variables.
- `//` line comments and `/* ... */` block comments, without treating comment
  markers inside quoted strings as comments.
- `if (condition) { ... } else { ... }`, including `else if` chains. Bodies
  use braces in this subset.
- `while (condition) { ... }` with braces and a 10,000-iteration safety limit.
  There is no `for`, `break`, or `continue` support yet.
- Function declarations with up to four parameters, local statements, and
  `return` expressions; function calls within Mathlog's normal call-depth
  limit.
- Decimal number literals, single- or double-quoted strings, `true`, `false`,
  `null`, and `undefined`.
- `+`, `-`, `*`, `/`, `%`, numeric comparisons, equality, `&&`, `||`, `!`,
  unary signs, and parentheses. String concatenation is supported; string
  ordering is rejected rather than given different semantics.
- `String`, `Number`, `Boolean`, and `alert`.
- `document.getElementById(id).textContent` and `.value` reads/writes, plus
  `.innerHTML` assignment (sanitized by the generated Host facade).
- `document.getElementById(id).addEventListener("click" | "input" | "submit",
  function() { ... })`; a named function declaration can also be used as the
  handler. Event objects and event parameters are not provided by this subset.

HTML `<script>` bodies are extracted and run by the Mathlog interpreter. They
are removed from the rendered HTML; inline `on*` attributes and `srcdoc` are
removed by a best-effort sanitizer. This is not a complete HTML5 security
sanitizer or a full browser security boundary.

## Explicit limitations

- No general JavaScript engine: no full syntax, standard library, modules,
  closures, objects/arrays, `for` loops, `break`/`continue`, or other syntax
  outside the list above.
- No complete DOM, CSS layout engine, browser chrome, tabs, downloads, media,
  or full HTML5 parsing.
- Remote URL loading depends on direct network/CORS behavior, destination
  availability, and—when explicitly enabled—the development proxy. It is not
  a guarantee of compatibility with every Internet site.
- The generated web target is the graphical deliverable. WASM host stubs do
  not provide a graphical DOM implementation.

## Architecture and tests

- `browser/js_subset.mlog`: tagged values, environments, expression parser,
  functions, statements, DOM operations, and event dispatch — all Mathlog.
- `browser/mathlog_web.mlog`: HTML script extraction/sanitization, page state,
  navigation history, and the browser entry points — all Mathlog.
- `browser/index.html`: graphical Host shell and thin fetch/event bridge.
- `browser/serve.py`: static preview server plus the same-origin development
  fetch proxy (loopback by default; remote only with `--allow-remote`).
- `browser/serve_test.py`: offline policy tests for remote opt-in, loopback,
  credential rejection, final-URL forwarding, and the response-size limit.
- `src/host.rs` / `src/host_stub.rs`: native/WASM host facade boundary.
- `src/mir_backend.rs`: generated JavaScript runtime facade; it does not
  implement the browser interpreter.

Run the automated checks with:

```sh
cargo test
./browser/build.sh
python3 -m unittest discover -s browser -p 'serve_test.py'
# Or, against an existing generated artifact:
node browser/smoke.js browser/dist/app.js
node browser/ui_smoke.js browser/dist/app.js browser/dist/index.html
```

`tests/web_browser.rs` builds the Mathlog source to JavaScript in a temporary
directory and runs both the DOM/event/history smoke test and the graphical
shell boot/Run/click test, including direct/proxy fallback behavior. The older
`tests/browser.rs` continues to cover the retained native foundation only.
The Python proxy tests use local fake upstream responses and need no Internet
access.
