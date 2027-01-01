/** Convert a signed 64-bit integer or ratio, rejecting rounded integral values.
 * @param {unknown} value @returns {number} */
function ratioNumber(value) {
  const check = (/** @type {unknown} */ part) => {
    if (typeof part !== "bigint" || part < -(2n ** 63n) || part >= 2n ** 63n) bad("ratio parts must be signed 64-bit bigints");
    return /** @type {bigint} */ (part);
  };
  const pair = typeof value === "bigint" ? {num: value, den: 1n} : value;
  if (typeof pair !== "object" || pair === null || !("num" in pair) || !("den" in pair)) bad("expected a bigint or { num, den }");
  const num = check(pair.num), den = check(pair.den);
  if (den === 0n) bad("ratio denominator must not be zero");
  if (num % den === 0n && BigInt(Number(num / den)) !== num / den) bad("integer cannot be represented exactly as a number");
  return Number(num) / Number(den);
}

/** @param {unknown} value @param {(value: unknown) => number} convert @returns {unknown} */
function mapNumbers(value, convert) {
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Array.from(/** @type {ArrayLike<unknown>} */ (value), x => mapNumbers(x, convert));
  return convert(value);
}

/** @param {unknown} value @returns {number} */
function singleNumber(value) {
  if (typeof value !== "number" || !Number.isFinite(value) || !Number.isFinite(Math.fround(value))) bad("number is outside the finite f32 range");
  return Math.fround(value);
}

/** Round every real result, retaining null and record layouts.
 * @param {unknown} value @returns {unknown} */
function singleResult(value) {
  if (value === null) return null;
  if (typeof value === "number") return singleNumber(value);
  if (Array.isArray(value)) return Object.freeze(value.map(singleResult));
  return Object.freeze(Object.fromEntries(Object.entries(/** @type {object} */ (value)).map(([k, v]) => [k, singleResult(v)])));
}

/** @param {object} target @param {object} single @param {string} name @param {number[]} counts @param {boolean} f32 @param {boolean} ratio */
function numberForms(target, single, name, counts, f32, ratio) {
  const t = /** @type {Record<string, (...args: never[]) => unknown>} */ (target);
  const s = /** @type {Record<string, (...args: never[]) => unknown>} */ (single);
  const plain = t[name], narrow = s[name];
  if (f32) t[name + "F32"] = (...args) => singleResult(narrow(.../** @type {never[]} */ (args.map((v, i) => counts.includes(i) ? v : mapNumbers(v, singleNumber)))));
  if (ratio) t[name + "Ratio"] = (...args) => plain(.../** @type {never[]} */ (args.map((v, i) => counts.includes(i) ? v : mapNumbers(v, ratioNumber))));
}
