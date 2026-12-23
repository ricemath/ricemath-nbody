import { NbodyError, STATUS } from "../../wasm/js/nbody.js";
import type { Nbody } from "../../wasm/js/nbody.js";

export const ExcelErrorCode = { num: "#NUM!", na: "#N/A", value: "#VALUE!" } as const;
export type ExcelErrorCode = (typeof ExcelErrorCode)[keyof typeof ExcelErrorCode];
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Nbody | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  Object.assign(new Error(message), { code });

export function setEngine(value: Nbody): void {
  current = value;
}

export function engine(): Nbody {
  if (!current) throw new Error("Nbody engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

// Kinds of the uncertain forms: 6 bad std_dev and 7 bad correlation are bad input; 8 unavailable.
function errorCode(kind: number): ExcelErrorCode {
  if (kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE || kind === 6 || kind === 7)
    return ExcelErrorCode.num;
  return kind === 8 ? ExcelErrorCode.na : ExcelErrorCode.value;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof NbodyError)) throw error;
    const kind = error.status % 256;
    const code = errorCode(kind);
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}
