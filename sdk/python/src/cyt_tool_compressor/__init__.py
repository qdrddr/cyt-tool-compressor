"""cyt-tool-compressor Python bindings."""

from __future__ import annotations

from cyt_tool_compressor._native import protocol_from_str, transform as _transform_native
from cyt_tool_compressor._native import version as version

__all__ = ["transform", "protocol_from_str", "version"]


def transform(protocol: str, body: dict, **opts: object) -> tuple[dict, dict]:
    """Transform a request body; returns (body, report) dicts."""
    body_out, report_out = _transform_native(protocol, body, **opts)
    return body_out, report_out
