// Re-export types from the NAPI binding built into this package directory.
// eslint-disable-next-line @typescript-eslint/no-require-imports
const binding = require("../cyt-tool-compressor.sdk.node") as {
  transform(
    protocol: string,
    body: unknown,
    options?: TransformOptionsJs,
  ): TransformOutput;
  version(): string;
};

export type TransformOptionsJs = {
  injectMode?: string;
  bm25ScoreTool?: number;
  passThroughOnError?: boolean;
};

export type TransformOutput = {
  body: unknown;
  report: unknown;
};

export function transform(
  protocol: string,
  body: unknown,
  options?: TransformOptionsJs,
): TransformOutput {
  return binding.transform(protocol, body, options);
}

export function version(): string {
  return binding.version();
}
