# Mathlog Browser

A native Linux text browser whose document engine is written in **Mathlog**.
It is intentionally a small, readable browser rather than a wrapper around an
existing browser engine.

## Requirements

- **Linux** with a native Rust toolchain. The crate declares Rust **1.75 or
  newer**; use a current stable Rust/Cargo installation if possible.
- A working Rust linker (`cc`/GCC or the toolchain's linker). No third-party
  Rust crates are required by Mathlog.
- **`curl` on `PATH` for HTTPS only**. Plain HTTP uses Mathlog's native TCP/HTTP
  transport and does not need curl.
- Network access to the sites being browsed. The full backend test suite also
  uses GCC and Node.js for its C and JavaScript parity tests; they are not
  needed just to build the native browser.

## Installation and build

From a checkout of the repository, at its root directory:

```sh
# Optional: verify the compiler and all integration tests first.
cargo test

# Build mlc in release mode and compile the Mathlog browser to native Linux.
./browser/build.sh
```

The build creates `browser/dist/app`. The generated `browser/dist/main.rs` and
the executable are build artifacts and are intentionally ignored by Git.

To install from the GitHub branch used for this work:

```sh
git clone https://github.com/drsaoudimo/mathlog.git
cd mathlog
git checkout arena/14ebf3e3-mathlog
./browser/build.sh
```

## Run

Open a page directly, optionally listing its links:

```sh
./browser/dist/app https://example.com
./browser/dist/app http://127.0.0.1:8080/page --links
```

For a local test, serve a directory with any static HTTP server, for example:

```sh
python3 -m http.server 8080 --bind 127.0.0.1
# In another terminal:
./browser/dist/app http://127.0.0.1:8080/ --links
```

Run without arguments for the interactive prompt:

```text
open URL       open a page (http:// is added when omitted)
back           go to the previous page
forward        go to the next page
reload         fetch the current page again
links          list numbered links and their resolved URLs
history        show back-history and the current URL
url            show the current URL
save PATH      save the current HTML source
quit           exit
```

## Architecture

- `mathlog_browser.mlog` implements HTML tokenization, tag/attribute scanning,
  entity decoding, text rendering, link extraction, URL display, and back /
  forward history.
- `src/host.rs` is the narrow Linux host boundary: TCP HTTP, file I/O,
  arguments, stdin, environment variables, and HTTPS through the system curl.
- Mathlog's existing MIR-to-Rust backend emits the optimized native executable.
  The generated Rust is the language runtime/ABI, not a second browser
  implementation.
- Responses are limited to 8 MiB, redirects to five hops, and network operations
  have a 20 second timeout. Plain HTTP requests `Accept-Encoding: identity`;
  curl handles compressed HTTPS responses.

## Current scope / limitations

This is a **text-mode browser foundation**, not a claim to be Chrome-equivalent.
It does not execute JavaScript, render a graphical DOM, implement full CSS
layout, load images/video, or provide tabs/tab groups. HTML is handled as a
streaming token stream; malformed markup is tolerated on a best-effort basis.
The renderer handles common block elements, headings, lists, links, alt text,
and basic entities. HTTPS depends on the host curl binary because Rust's
standard library does not provide TLS.

The browser engine remains Mathlog even though the host runtime necessarily
crosses into the OS. No existing browser engine or third-party HTML parser is
used.
