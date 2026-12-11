import test from "node:test";
import assert from "node:assert/strict";
import { transform } from "cyt-tool-compressor";

test("transform skipped from npm package", () => {
  const body = {
    messages: [
      { role: "user", content: [{ type: "tool_result", content: "x" }] },
    ],
    tools: [{ name: "mcp__a__b", input_schema: {} }],
  };
  const { body: out, report } = transform("anthropic/message", body);
  assert.equal(report.status, "skipped");
  assert.deepEqual(out, body);
});
