#!/usr/bin/env python3
"""Serve the generated browser and a small loopback-only fetch proxy.

The preview browser runs outside the sandbox, so a browser cannot fetch
http://127.0.0.1:PORT directly.  The UI sends those requests to this same-origin
endpoint instead.  Remote Internet URLs are deliberately not proxied: they stay
subject to the normal browser CORS policy.

This is a development/preview server, not a production Internet proxy.
"""
from __future__ import annotations

import argparse
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import parse_qs, quote, urlsplit
from urllib.request import Request, urlopen

MAX_RESPONSE_BYTES = 8 * 1024 * 1024
LOOPBACK_HOSTS = {"localhost", "127.0.0.1", "::1", "[::1]"}


class PreviewHandler(SimpleHTTPRequestHandler):
    def do_GET(self) -> None:  # noqa: N802 - stdlib handler API
        if urlsplit(self.path).path == "/api/fetch":
            self._proxy_fetch()
            return
        super().do_GET()

    def _proxy_fetch(self) -> None:
        query = parse_qs(urlsplit(self.path).query, keep_blank_values=True)
        values = query.get("url", [])
        if len(values) != 1 or not values[0].strip():
            self._send_text(400, "expected exactly one url query parameter")
            return
        target = values[0].strip()
        parsed = urlsplit(target)
        if parsed.scheme not in {"http", "https"} or not parsed.hostname:
            self._send_text(400, "only absolute http:// and https:// URLs are allowed")
            return
        if parsed.username or parsed.password:
            self._send_text(400, "URL credentials are not allowed")
            return
        if parsed.hostname not in LOOPBACK_HOSTS:
            self._send_text(403, "the preview proxy permits loopback URLs only")
            return
        if parsed.path == "/api/fetch":
            self._send_text(400, "recursive proxy requests are not allowed")
            return

        request = Request(
            target,
            headers={
                "User-Agent": "MathlogBrowserPreview/1.0",
                "Accept": "text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.1",
                "Accept-Encoding": "identity",
            },
        )
        try:
            with urlopen(request, timeout=20) as response:  # nosec B310 - loopback allowlist above
                status = response.status
                final_url = response.geturl()
                content_type = response.headers.get("Content-Type", "text/html; charset=utf-8")
                body = response.read(MAX_RESPONSE_BYTES + 1)
        except HTTPError as error:
            # Preserve useful HTTP error pages just like a normal browser does.
            status = error.code
            final_url = error.geturl()
            content_type = error.headers.get("Content-Type", "text/html; charset=utf-8")
            body = error.read(MAX_RESPONSE_BYTES + 1)
        except (URLError, TimeoutError, OSError, ValueError) as error:
            self._send_text(502, f"preview fetch failed: {error}")
            return

        if len(body) > MAX_RESPONSE_BYTES:
            self._send_text(413, "response exceeds the 8 MiB preview limit")
            return
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        # ASCII-only header value; the UI decodes it before displaying the URL.
        self.send_header("X-Mathlog-Final-Url", quote(final_url, safe=""))
        self.end_headers()
        self.wfile.write(body)

    def _send_text(self, status: int, message: str) -> None:
        body = message.encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", default="browser/dist")
    parser.add_argument("--host", default="0.0.0.0")
    parser.add_argument("--port", type=int, default=8080)
    args = parser.parse_args()
    directory = Path(args.directory).resolve()
    if not directory.is_dir():
        parser.error(f"directory does not exist: {directory}")
    handler = partial(PreviewHandler, directory=str(directory))
    server = ThreadingHTTPServer((args.host, args.port), handler)
    print(f"Mathlog preview: http://{args.host}:{args.port}/ (loopback proxy enabled)", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
