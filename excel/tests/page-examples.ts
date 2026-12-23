import * as functions from "../src/functions.ts";

/** Replay literal Excel formulas through the same handlers used by Office.js. */
export function replayFormula(formula: string): string {
  const match = /^=NBODY\.([A-Z_0-9]+)\((.*)\)$/.exec(formula);
  if (!match) throw new Error(`Unsupported example: ${formula}`);
  const args = (match[2] ?? "").split(/,(?![^{]*})/).map((text) => {
    const arg = text.trim();
    if (arg.startsWith("{")) {
      return arg
        .slice(1, -1)
        .split(";")
        .map((row) => row.split(",").map(Number));
    }
    return Number(arg);
  });
  const handlers = functions as unknown as Record<string, (...values: unknown[]) => unknown>;
  const handler = handlers[(match[1] ?? "").toLowerCase()];
  if (!handler) throw new Error(`Missing handler: ${formula}`);
  try {
    const result = handler(...args);
    if (result === false) return "FALSE";
    const values = typeof result === "number" ? [result] : (result as (number | string)[][]).flat();
    return values
      .map((value) =>
        typeof value === "string" ? JSON.stringify(value) : String(Number(value.toPrecision(12))),
      )
      .join(" ");
  } catch (error: unknown) {
    const code = (error as { code?: string }).code;
    if (!code) throw error;
    return code;
  }
}
