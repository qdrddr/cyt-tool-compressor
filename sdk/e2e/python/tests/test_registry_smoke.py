from __future__ import annotations

import cyt_tool_compressor


def test_transform_skipped_from_registry() -> None:
    body = {
        "messages": [
            {"role": "user", "content": [{"type": "tool_result", "content": "x"}]},
        ],
        "tools": [{"name": "mcp__a__b", "input_schema": {}}],
    }
    out, report = cyt_tool_compressor.transform("anthropic/message", body)
    assert report["status"] == "skipped"
    assert out == body
