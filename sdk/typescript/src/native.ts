import { createRequire } from "node:module";

const require = createRequire(import.meta.url);

const native = require("../native.cjs") as typeof import("../native.d.ts");

export type TransformOptionsJs = import("../native.d.ts").TransformOptionsJs;
export type TransformOutput = import("../native.d.ts").TransformOutput;

export const transform = native.transform;
export const version = native.version;
