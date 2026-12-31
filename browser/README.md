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
- Network access and CORS permission for remote pages loaded with the address
  bar. The bundled sample works without a network request.

## Build

From the repository root:

```sh
./browser/build.sh
```

The build checks the Mathlog source, compiles it to JavaScript, copies the
graphical shell, and runs `browser/smoke.js`. The deliverable is:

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
files and provides a same-origin `/api/fetch` proxy for **loopback URLs only**.
This is needed because a browser outside the sandbox cannot fetch
`127.0.0.1`/`localhost` directly. Remote Internet URLs are not proxied and
remain subject to their normal CORS policy. The proxy has a 20-second timeout
and an 8 MiB response limit; do not expose it as a production Internet proxy.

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
JavaScript interpreter. `fetch` is subject to normal browser CORS rules.

## JavaScript subset

The supported language is intentionally small; it is **not full JavaScript**.

- `var`, `let`, and `const` declarations, one initialized declarator per
  statement (a declaration without an initializer creates `undefined`).
- Assignment to variables.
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
  closures, objects/arrays, loops, or `if` statements in the current subset.
- No complete DOM, CSS layout engine, browser chrome, tabs, downloads, media,
  or full HTML5 parsing.
- Comments and other JavaScript syntax outside the list above are not part of
  the supported subset.
- Remote URL loading depends on the destination's CORS policy.
- The generated web target is the graphical deliverable. WASM host stubs do
  not provide a graphical DOM implementation.

## Architecture and tests

- `browser/js_subset.mlog`: tagged values, environments, expression parser,
  functions, statements, DOM operations, and event dispatch — all Mathlog.
- `browser/mathlog_web.mlog`: HTML script extraction/sanitization, page state,
  navigation history, and the browser entry points — all Mathlog.
- `browser/index.html`: graphical Host shell and thin fetch/event bridge.
- `browser/serve.py`: static preview server plus the loopback-only same-origin
  fetch proxy used when the preview browser cannot reach sandbox localhost.
- `src/host.rs` / `src/host_stub.rs`: native/WASM host facade boundary.
- `src/mir_backend.rs`: generated JavaScript runtime facade; it does not
  implement the browser interpreter.

Run the automated checks with:

```sh
cargo test
./browser/build.sh
# Or, against an existing generated artifact:
node browser/smoke.js browser/dist/app.js
node browser/ui_smoke.js browser/dist/app.js browser/dist/index.html
```

`tests/web_browser.rs` builds the Mathlog source to JavaScript in a temporary
directory and runs both the DOM/event/history smoke test and the graphical
shell boot/Run/click test. The older
`tests/browser.rs` continues to cover the retained native foundation only.
