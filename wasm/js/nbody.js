/** @typedef {number[] | Float32Array | Float64Array} Values */
/** @typedef {number | Values} Input */
/** @typedef {number | null | readonly number[] | Readonly<Record<string, readonly number[] | number>>} Result */
/** @typedef {object} ABI
 * @property {WebAssembly.Memory} memory
 * @property {(count: number) => number} rm_nbody_wasm_args
 * @property {(functionNumber: number) => number} rm_nbody_wasm_call
 * @property {(functionNumber: number) => number} rm_nbody_wasm_call_f32
 * @property {(nested: number, single: number) => number} rm_nbody_wasm_hybrid
 * @property {(kind: number, single: number) => number} rm_nbody_wasm_x13
 * @property {(kind: number, single: number) => number} rm_nbody_wasm_uncertain
 * @property {() => number} rm_nbody_wasm_unavailable_reason
 * @property {() => number} rm_nbody_wasm_result_ptr
 * @property {() => number} rm_nbody_wasm_result_len
 * @property {() => number} rm_nbody_wasm_error_ptr
 * @property {() => number} rm_nbody_wasm_function_count
 * @property {(functionNumber: number) => number} rm_nbody_wasm_function_name
 * @property {(status: number) => number} rm_nbody_wasm_status_name
 * @property {() => number} rm_nbody_wasm_version
 */

/** C error kinds; argument-specific statuses retain the complete C code. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100,
});

/** A module failure, with the complete status and the core input field. */
export class NbodyError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}: ${reason}`);
    this.name = "NbodyError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member, module function name, positional argument names, result layout.
// Layouts describe copies of module outputs; they perform no numerical work.
const table = [
  ["accelerations", "accelerations", "n softening mu pos", "array"],
  ["energy", "energy", "n softening mu pos vel", "scalar"],
  ["momentum", "momentum", "n mu vel", "array"],
  ["angularMomentum", "angular_momentum", "n mu pos vel", "array"],
  ["centerOfMass", "center_of_mass", "n mu pos vel", "pos vel"],
  ["toCenterOfMassFrame", "to_center_of_mass_frame", "n mu pos vel", "pos vel"],
  ["minFreeFallTime", "min_free_fall_time", "n mu pos", "scalar"],
  ["minCrossingTime", "min_crossing_time", "n pos vel", "scalar"],
  ["hillRadius", "hill_radius", "a e mu_body mu_central", "scalar"],
  ["virialRatio", "virial_ratio", "n softening mu pos vel", "scalar"],
  ["leapfrogKdk", "leapfrog_kdk", "n softening dt steps mu pos vel acc", "pos vel acc"],
  ["leapfrogDkd", "leapfrog_dkd", "n softening dt steps mu pos vel acc", "pos vel acc"],
  ["yoshida4", "yoshida4", "n softening dt steps mu pos vel acc", "pos vel acc"],
  ["tripleJump6", "triple_jump6", "n softening dt steps mu pos vel acc", "pos vel acc"],
  ["tripleJump8", "triple_jump8", "n softening dt steps mu pos vel acc", "pos vel acc"],
  ["toJacobi", "to_jacobi", "n mu pos vel", "out_pos out_vel"],
  ["fromJacobi", "from_jacobi", "n mu pos vel", "out_pos out_vel"],
  ["closestPair", "closest_pair", "n pos", "closest"],
  ["linearClosestApproach", "linear_closest_approach", "r1 v1 r2 v2 dt", "approach"],
  ["kick", "kick", "n h vel acc", "array"],
  ["drift", "drift", "n h pos vel", "array"],
  ["add", "add", "a b", "array"],
  ["sub", "sub", "a b", "array"],
  ["scale", "scale", "s a", "array"],
  ["dot", "dot", "a b", "scalar"],
  ["cross", "cross", "a b", "array"],
  ["norm", "norm", "a", "scalar"],
  ["linearCollisionTime", "linear_collision_time", "r1 v1 r2 v2 radius_sum dt", "optional"],
  ["mergePair", "merge_pair", "mu1 r1 v1 mu2 r2 v2", "merge"],
  ["changeoverWeight", "changeover_weight", "r r_crit", "scalar"],
  ["changeoverWeightDerivative", "changeover_weight_derivative", "r r_crit", "scalar"],
  ["mutualHillRadius", "mutual_hill_radius", "a1 a2 mu1 mu2 mu_central", "scalar"],
  ["suzuki4", "suzuki4", "n softening dt steps mu pos vel acc", "pos vel acc"],
  ["suzuki6", "suzuki6", "n softening dt steps mu pos vel acc", "pos vel acc"],
  ["momentOfInertia", "moment_of_inertia", "n mu pos", "scalar"],
  ["momentOfInertiaRate", "moment_of_inertia_rate", "n mu pos vel", "scalar"],
  ["inertiaTensor", "inertia_tensor", "n mu pos", "array"],
  ["keplerDrift", "kepler_drift", "gm dt pos vel", "pos vel"],
  ["wisdomHolman", "wisdom_holman", "n dt steps mu pos vel acc jpos jvel", "pos vel acc jpos jvel"],
  ["leapfrogKdkCompensated", "leapfrog_kdk_compensated", "n softening dt steps mu pos vel acc pos_c vel_c", "pos vel acc pos_c vel_c"],
  ["pairSemiMajorAxis", "pair_semi_major_axis", "mu_pair dr dv", "scalar"],
  ["pairEccentricity", "pair_eccentricity", "mu_pair dr dv", "scalar"],
  ["minPairPeriod", "min_pair_period", "n mu pos vel", "scalar"],
  ["yoshida6", "yoshida6", "n softening dt steps mu pos vel acc", "pos vel acc"],
];

// Members with an uncertain form: kind of rm_nbody_wasm_uncertain, input names, output names.
/** @type {Record<string, [number, string[], string[]]>} */
const uncertainKinds = {
  hillRadius: [0, ["a", "e", "mu_body", "mu_central"], []],
  changeoverWeight: [1, ["r", "r_crit"], []],
  changeoverWeightDerivative: [2, ["r", "r_crit"], []],
  mutualHillRadius: [3, ["a1", "a2", "mu1", "mu2", "mu_central"], []],
};

/** A simple record `{ value, stdDev }`; arrays, typed arrays and null are not records.
 * @param {unknown} x @returns {x is {value: number, stdDev?: number}} */
function isRecord(x) {
  return typeof x === "object" && x !== null && !Array.isArray(x) && !ArrayBuffer.isView(x);
}

/** @param {string} reason @returns {never} */
function bad(reason) { throw new NbodyError(STATUS.BAD_CALL, "bad_call", "", reason); }

/** @param {string} layout @param {number[]} values @returns {Result} */
function result(layout, values) {
  if (layout === "scalar") return values[0];
  if (layout === "optional") return values.length ? values[0] : null;
  if (layout === "array") return Object.freeze(values);
  if (layout === "closest") return Object.freeze({i: values[0], j: values[1], distance: values[2]});
  if (layout === "approach") return Object.freeze({time: values[0], distance: values[1]});
  if (layout === "merge") return Object.freeze({mu: values[0], pos: Object.freeze(values.slice(1, 4)), vel: Object.freeze(values.slice(4))});
  const fields = layout.split(" ");
  const width = values.length / fields.length;
  return Object.freeze(Object.fromEntries(fields.map((field, i) => [field, Object.freeze(values.slice(i * width, (i + 1) * width))])));
}

/** The module file packaged next to this file (see wasm/build-npm.sh). */
const PACKAGED = "nbody.wasm";

/** Read the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(PACKAGED, import.meta.url);
  const proc = /** @type {{process?: {versions?: {node?: string}}}} */ (globalThis).process;
  if (proc?.versions?.node) {
    // Variable specifiers keep the browser bundle and the type check free of Node typings.
    const fsName = "node:fs/promises", urlName = "node:url";
    /** @type {{readFile(path: string): Promise<Uint8Array>}} */
    const fs = await import(fsName);
    /** @type {{fileURLToPath(url: URL): string}} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/** Load caller-supplied bytes or a compiled module; with no argument, the packaged nbody.wasm.
 * The module has no imports.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packaged();
  // Keep the caller's backing buffer; WebAssembly.compile validates it at runtime.
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    /** @type {BufferSource} */ (source instanceof ArrayBuffer ? source : new Uint8Array(source.buffer, source.byteOffset, source.byteLength)));
  const instance = await WebAssembly.instantiate(module, {});
  const exports = /** @type {ABI} */ (instance.exports);
  /** @param {number} ptr */
  function text(ptr) {
    const bytes = new Uint8Array(exports.memory.buffer);
    let end = ptr;
    while (bytes[end] !== 0 && end < bytes.length) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  }
  const count = exports.rm_nbody_wasm_function_count();
  const functionNames = Object.freeze(Array.from({length: count}, (_, i) => text(exports.rm_nbody_wasm_function_name(i))));
  const version = text(exports.rm_nbody_wasm_version());
  /** @param {"rm_nbody_wasm_call" | "rm_nbody_wasm_call_f32"} entry */
  function precision(entry) {
    /** @param {string} name @param {Values} args @returns {number[]} */
    function call(name, args) {
      const number = functionNames.indexOf(name);
      if (number < 0) bad(`unknown function: ${name}`);
      return send(args, () => exports[entry](number));
    }
    /** @param {Values} args @param {() => number} invoke @returns {number[]} */
    function send(args, invoke) {
      if (args.length > 16777216) bad("argument list too long");
      const ptr = exports.rm_nbody_wasm_args(args.length);
      if (!ptr) bad("argument allocation failed");
      const input = new DataView(exports.memory.buffer);
      args.forEach((value, i) => input.setFloat64(ptr + i * 8, value, true));
      const status = invoke();
      if (status !== STATUS.OK) {
        const detail = exports.rm_nbody_wasm_error_ptr();
        const field = text(detail + 48);
        const reason = text(detail + 80);
        const code = text(exports.rm_nbody_wasm_status_name(status));
        throw new NbodyError(status, code, field, reason);
      }
      const out = exports.rm_nbody_wasm_result_ptr();
      const length = exports.rm_nbody_wasm_result_len();
      const view = new DataView(exports.memory.buffer);
      return Array.from({length}, (_, i) => view.getFloat64(out + i * 8, true));
    }
    const flatten = (/** @type {Input[]} */ args) => args.flatMap(arg => typeof arg === "number" ? [arg] : Array.from(arg));
    /** @type {Record<string, (...args: Input[]) => Result>} */
    const members = {};
    /** Uncertain call: one record or plain number for each input; the inputs are independent.
     * @param {string} member @param {number} kind @param {string[]} names @param {Input[]} args @returns {Result} */
    function uncertain(member, kind, names, args) {
      /** @type {number[]} */
      const flat = [];
      args.forEach((arg, i) => {
        const input = names[i];
        if (typeof arg === "number") { flat.push(arg, 0); return; }
        if (isRecord(arg) && arg.constructor?.name === "Uncertain") {
          bad(`${member}: argument ${input} is an Uncertain object, its correlations would be lost; pass { value, stdDev }`);
        }
        if (!isRecord(arg) || typeof arg.value !== "number" || !("stdDev" in arg)) {
          bad(`${member}: argument ${input} is not a number or a record { value, stdDev }`);
        }
        flat.push(arg.value, Number(arg.stdDev));
      });
      const v = send(flat, () => exports.rm_nbody_wasm_uncertain(kind, single));
      const reason = text(exports.rm_nbody_wasm_unavailable_reason());
      const width = 4 + (kind === 4 ? 3 : names.length);
      /** @type {string[]} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      /** @param {number} row @param {string} output */
      const output = (row, output) => {
        const o = row * width;
        if (v[o + 3]) { unavailable[output] = reason; return null; }
        if (v[o + 2]) {
          const message = `near_limit: ${names[v[o + 2] - 1]}`;
          if (!warnings.includes(message)) warnings.push(message);
        }
        return Object.freeze({value: v[o], stdDev: v[o + 1], gradient: Object.freeze(v.slice(o + 4, o + width))});
      };
      const fields = kind === 4 ? ["length", "mass", "time"].map((f, i) => [f, output(i, f)]) : null;
      const body = fields ? Object.fromEntries(fields) : output(0, member);
      const done = {...body, warnings: Object.freeze(warnings)};
      if (Object.keys(unavailable).length) done.unavailable = Object.freeze(unavailable);
      for (const w of warnings) console.warn(w);
      return Object.freeze(done);
    }
    for (const [member, name, arguments_, layout] of table) {
      const known = uncertainKinds[member];
      members[member] = (...args) => {
        if (args.length !== arguments_.split(" ").length) bad(`wrong argument count for ${member}`);
        // The record is looked for only after the plain path finds an argument that is not a number.
        if (known && args.some(arg => typeof arg !== "number" && isRecord(arg))) return uncertain(member, known[0], known[1], args);
        return result(layout, call(name, flatten(args)));
      };
    }
    const single = entry === "rm_nbody_wasm_call" ? 0 : 1;
    /** @param {number} nested @param {number} count @returns {(...args: Input[]) => Result} */
    const hybrid = (nested, count) => (...args) => {
      if (args.length !== count) bad("wrong argument count for a hybrid method");
      return result("pos vel", send(flatten(args), () => exports.rm_nbody_wasm_hybrid(nested, single)));
    };
    /** @param {number} kind @param {number} count @param {(v: number[], a: Input[]) => Result} shape @returns {(...args: Input[]) => Result} */
    const x13 = (kind, count, shape) => (...args) => {
      if (args.length !== count) bad("wrong argument count for an x13 function");
      return shape(send(flatten(args), () => exports.rm_nbody_wasm_x13(kind, single)), args);
    };
    const frozen = (/** @type {number[]} */ v) => Object.freeze(v);
    const unit = (/** @type {number[]} */ v) => ({length: v[0], mass: v[1], time: v[2]});
    /** @param {number[]} v @param {Input[]} a */
    const posVel = (v, a) => { const k = 3 * Number(a[0]); return Object.freeze({pos: frozen(v.slice(0, k)), vel: frozen(v.slice(k))}); };
    const tree = Object.freeze({
      accelerationsBarnesHut: x13(1, 5, (v) => frozen(v)),
      accelerationsTiled: x13(0, 5, (v) => frozen(v)),
    });
    const units = Object.freeze({
      henon: (/** @type {Input[]} */ ...args) => {
        if (args.length === 3 && args.some(arg => typeof arg !== "number" && isRecord(arg))) return uncertain("henon", 4, ["total_mass", "virial_radius", "g"], args);
        return x13(2, 3, (v) => Object.freeze(unit(v)))(...args);
      },
      toHenon: x13(3, 4, (v, a) => {
        const n = Number(a[0]);
        return Object.freeze({...unit(v), mu: frozen(v.slice(3, 3 + n)),
          pos: frozen(v.slice(3 + n, 3 + 4 * n)), vel: frozen(v.slice(3 + 4 * n))});
      }),
      toPhysical: x13(4, 6, posVel),
      fromPhysical: x13(5, 6, posVel),
    });
    return {members: Object.freeze({...members, call}), hybrid: Object.freeze({c99: hybrid(0, 8), dll98: hybrid(1, 10)}), tree, units};
  }
  const f64 = precision("rm_nbody_wasm_call"), f32 = precision("rm_nbody_wasm_call_f32");
  return Object.freeze({version, exports, functionNames, f64: f64.members, f32: f32.members,
    hybrid: Object.freeze({f64: f64.hybrid, f32: f32.hybrid}),
    tree: Object.freeze({f64: f64.tree, f32: f32.tree}),
    units: Object.freeze({f64: f64.units, f32: f32.units})});
}
