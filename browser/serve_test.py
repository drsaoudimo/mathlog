#!/usr/bin/env python3
"""Offline tests for the development preview fetch proxy."""
from __future__ import annotations

import tempfile
import threading
import unittest
import urllib.request
from functools import partial
from http.server import ThreadingHTTPServer
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.parse import quote, unquote

try:
    from browser import serve
except ImportError:  # unittest discovery with browser/ as the start directory
    import serve


class FakeResponse:
    def __init__(self, body: bytes, final_url: str, status: int = 200) -> None:
        self.body = body
        self.status = status
        self.final_url = final_url
        self.headers = {"Content-Type": "text/html; charset=utf-8"}

    def __enter__(self) -> "FakeResponse":
        return self

    def __exit__(self, *_args: object) -> None:
        return None

    def geturl(self) -> str:
        return self.final_url

    def read(self, limit: int) -> bytes:
        return self.body[:limit]


class PreviewProxyTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp_dir = tempfile.TemporaryDirectory()
        self.servers: list[ThreadingHTTPServer] = []

    def tearDown(self) -> None:
        for server in self.servers:
            server.shutdown()
            server.server_close()
        self.temp_dir.cleanup()

    def start_preview(self, allow_remote: bool) -> str:
        serve.PreviewHandler.allow_remote = allow_remote
        handler = partial(serve.PreviewHandler, directory=self.temp_dir.name)
        server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
        self.servers.append(server)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        return f"http://127.0.0.1:{server.server_port}"

    def fetch(self, base: str, target: str) -> tuple[int, bytes, object]:
        url = base + "/api/fetch?url=" + quote(target, safe="")
        try:
            with urllib.request.urlopen(url, timeout=5) as response:
                return response.status, response.read(), response.headers
        except HTTPError as error:
            return error.code, error.read(), error.headers

    def test_remote_proxy_is_disabled_by_default(self) -> None:
        base = self.start_preview(allow_remote=False)
        with patch.object(serve, "urlopen") as upstream:
            status, _body, _headers = self.fetch(base, "https://example.com/")
        self.assertEqual(status, 403)
        upstream.assert_not_called()

    def test_loopback_proxy_remains_available_by_default(self) -> None:
        base = self.start_preview(allow_remote=False)
        target = "http://127.0.0.1/page"
        response = FakeResponse(b"local", target)
        with patch.object(serve, "urlopen", return_value=response) as upstream:
            status, body, _headers = self.fetch(base, target)
        self.assertEqual(status, 200)
        self.assertEqual(body, b"local")
        self.assertEqual(upstream.call_args.kwargs["timeout"], 20)
        self.assertEqual(upstream.call_args.args[0].full_url, target)

    def test_opt_in_remote_proxy_preserves_final_url(self) -> None:
        base = self.start_preview(allow_remote=True)
        target = "https://example.com/start"
        final_url = "https://example.com/final"
        response = FakeResponse(b"remote", final_url)
        with patch.object(serve, "urlopen", return_value=response) as upstream:
            status, body, headers = self.fetch(base, target)
        self.assertEqual(status, 200)
        self.assertEqual(body, b"remote")
        self.assertEqual(unquote(headers["X-Mathlog-Final-Url"]), final_url)
        self.assertEqual(upstream.call_args.args[0].full_url, target)

    def test_credentials_are_rejected_even_with_remote_opt_in(self) -> None:
        base = self.start_preview(allow_remote=True)
        with patch.object(serve, "urlopen") as upstream:
            status, _body, _headers = self.fetch(base, "https://user:pass@example.com/")
        self.assertEqual(status, 400)
        upstream.assert_not_called()

    def test_response_size_limit_is_enforced(self) -> None:
        base = self.start_preview(allow_remote=True)
        target = "https://example.com/large"
        response = FakeResponse(b"x" * (serve.MAX_RESPONSE_BYTES + 1), target)
        with patch.object(serve, "urlopen", return_value=response):
            status, _body, _headers = self.fetch(base, target)
        self.assertEqual(status, 413)


if __name__ == "__main__":
    unittest.main()
