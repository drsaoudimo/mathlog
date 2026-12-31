#!/usr/bin/env node
// Smoke-test the graphical shell's inline Host bridge with a small fake DOM.
// The app.js under test is still generated entirely from Mathlog.
"use strict";
const assert = require("assert");
const fs = require("fs");
const vm = require("vm");

const appPath = process.argv[2];
const htmlPath = process.argv[3];
if (!appPath || !htmlPath) {
  console.error("usage: node browser/ui_smoke.js browser/dist/app.js browser/dist/index.html");
  process.exit(2);
}

class Element {
  constructor(id) {
    this.id = id;
    this.textContent = "";
    this.innerHTML = "";
    this.value = "";
    this.className = "";
    this.listeners = {};
  }
  addEventListener(name, fn) {
    (this.listeners[name] || (this.listeners[name] = [])).push(fn);
  }
  fire(name, event) {
    for (const fn of this.listeners[name] || []) {
      fn(Object.assign({ preventDefault() {} }, event || {}));
    }
  }
  closest(selector) {
    return selector === "[id]" && this.id ? this : null;
  }
  getAttribute() { return null; }
}

const ids = [
  "page", "address", "location", "status", "out", "script", "back",
  "forward", "reload", "go", "sample", "run", "output", "increment", "field"
];
const elements = {};
for (const id of ids) elements[id] = new Element(id);
elements.address.value = "about:blank";
elements.output.textContent = "0";
elements.script.value = 'var message = "Hello from Mathlog";\ndocument.getElementById("output").textContent = message;';

const context = {
  document: { getElementById(id) { return elements[id] || null; } },
  console,
  alert() {},
  URL,
  window: { location: { href: "https://preview.test/" } },
  fetch() { throw new Error("unexpected network request"); }
};
vm.createContext(context);
vm.runInContext(fs.readFileSync(appPath, "utf8"), context, { filename: appPath });
const html = fs.readFileSync(htmlPath, "utf8");
const inline = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)]
  .map(match => match[1])
  .filter(source => source.trim())
  .pop();
assert(inline, "graphical shell inline script was not found");
vm.runInContext(inline, context, { filename: htmlPath + "#inline" });

assert(elements.page.innerHTML.includes("Mathlog graphical browser"));
assert(elements.status.textContent.includes("Sample ready"));
elements.run.fire("click");
assert.strictEqual(elements.output.textContent, "Hello from Mathlog");
const increment = new Element("increment");
elements.page.fire("click", { target: increment });
assert.strictEqual(elements.output.textContent, "1");

async function checkNetwork() {
  const requests = [];
  const settle = () => new Promise(resolve => setTimeout(resolve, 0));
  const proxyResponse = (target, body) => ({
    ok: true,
    status: 200,
    url: "/api/fetch",
    headers: {
      get(name) {
        return name === "X-Mathlog-Final-Url" ? encodeURIComponent(target) : null;
      }
    },
    text() { return Promise.resolve(body); }
  });
  const directResponse = (target, body) => ({
    ok: true,
    status: 200,
    url: target,
    headers: { get() { return null; } },
    text() { return Promise.resolve(body); }
  });
  context.fetch = (request) => {
    requests.push(request);
    if (request === "https://remote.test/cors") {
      return Promise.reject(new TypeError("Failed to fetch"));
    }
    if (request === "https://remote.test/missing") {
      return Promise.resolve({
        ok: false,
        status: 404,
        url: request,
        headers: { get() { return null; } },
        text() { return Promise.resolve("not found"); }
      });
    }
    if (request.startsWith("/api/fetch?url=")) {
      const target = decodeURIComponent(request.split("url=")[1]);
      if (target === "http://127.0.0.1:18080/page") {
        return Promise.resolve(proxyResponse(target, "<p>Proxied page</p>"));
      }
      return Promise.resolve(proxyResponse(target, "<p>Fallback page</p>"));
    }
    if (request === "https://remote.test/direct") {
      return Promise.resolve(directResponse(request, "<p>Direct page</p>"));
    }
    if (request === "https://preview.test/relative-page") {
      return Promise.resolve(directResponse(request, "<p>Relative page</p>"));
    }
    return Promise.reject(new Error("unexpected request: " + request));
  };

  elements.address.value = "http://127.0.0.1:18080/page";
  elements.go.fire("click");
  await settle();
  assert.strictEqual(requests.length, 1);
  assert(requests[0].startsWith("/api/fetch?url="), "loopback URL bypassed the same-origin proxy");
  assert.strictEqual(decodeURIComponent(requests[0].split("url=")[1]), "http://127.0.0.1:18080/page");
  assert(elements.page.innerHTML.includes("Proxied page"));
  assert.strictEqual(elements.address.value, "http://127.0.0.1:18080/page");

  elements.address.value = "/relative-page";
  elements.go.fire("click");
  await settle();
  assert.strictEqual(requests[1], "https://preview.test/relative-page", "relative URL was not resolved against the preview origin");
  assert(elements.page.innerHTML.includes("Relative page"));

  elements.address.value = "https://remote.test/direct";
  elements.go.fire("click");
  await settle();
  assert.strictEqual(requests[2], "https://remote.test/direct", "remote URL did not try direct fetch first");
  assert(elements.page.innerHTML.includes("Direct page"));

  elements.address.value = "https://remote.test/cors";
  elements.go.fire("click");
  await settle();
  assert.strictEqual(requests[3], "https://remote.test/cors");
  assert(requests[4].startsWith("/api/fetch?url="), "CORS failure did not use the proxy fallback");
  assert.strictEqual(decodeURIComponent(requests[4].split("url=")[1]), "https://remote.test/cors");
  assert(elements.page.innerHTML.includes("Fallback page"));
  assert.strictEqual(elements.address.value, "https://remote.test/cors");

  const beforeHttpError = requests.length;
  elements.address.value = "https://remote.test/missing";
  elements.go.fire("click");
  await settle();
  assert.strictEqual(requests.length, beforeHttpError + 1, "HTTP errors must not trigger proxy fallback");
  assert.strictEqual(requests[beforeHttpError], "https://remote.test/missing");
  assert(elements.status.textContent.includes("HTTP 404"), "HTTP error was not reported");
}

checkNetwork().then(() => {
  console.log("ok graphical shell: boot, controls, events, direct/proxy loading, HTTP errors, and relative URLs");
}).catch(error => {
  console.error(error);
  process.exit(1);
});
