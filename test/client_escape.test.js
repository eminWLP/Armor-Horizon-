import test from "node:test";
import assert from "node:assert/strict";
import { escapeHtml } from "../public/text_guard.js";

test("escapeHtml neutralizes HTML tags and event handler XSS payloads", () => {
  const payload = "<img src=x onerror=alert(1)>";
  const escaped = escapeHtml(payload);
  assert.equal(escaped.includes("<"), false, "escaped output must not contain raw '<'");
  assert.equal(escaped.includes("&lt;img"), true, "escaped output must contain '&lt;img'");

  const quotePayload = "\"'><script>alert('xss')</script>";
  const escapedQuotes = escapeHtml(quotePayload);
  assert.equal(escapedQuotes.includes("<"), false);
  assert.equal(escapedQuotes.includes(">"), false);
  assert.equal(escapedQuotes.includes('"'), false);
  assert.equal(escapedQuotes.includes("'"), false);
});
