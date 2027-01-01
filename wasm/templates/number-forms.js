/** Convert a signed 64-bit integer or ratio, rejecting rounded integral values.
 * @param {unknown} value @returns {number} */
function ratioNumber(value) {
  const check = (/** @type {unknown} */ part) => {
    if (typeof part !== "bigint" || part < -(2n ** 63n) || part >= 2n ** 63n) {
      bad("ratio parts must be signed 64-bit bigints");
    }
    return /** @type {bigint} */ (part);
  };
  const pair = typeof value === "bigint" ? {num: value, den: 1n} : value;
  if (typeof pair !== "object" || pair === null || !("num" in pair) || !("den" in pair)) {
    bad("expected a bigint or { num, den }");
  }
  const num = check(pair.num), den = check(pair.den);
  if (den === 0n) bad("ratio denominator must not be zero");
  if (num % den === 0n) {
    const whole = num / den;
    if (BigInt(Number(whole)) !== whole) bad("integer cannot be represented exactly as a number");
    return Number(whole);
  }
  // Normalize with integer shifts, then round the 53-bit significand once, ties to even.
  // Signed i64 parts keep the exponent within the normal f64 range.
  const sign = (num < 0n) === (den < 0n) ? 1 : -1;
  let n = num < 0n ? -num : num, d = den < 0n ? -den : den, exponent = 0;
  while (n < d) { n *= 2n; exponent--; }
  while (n >= 2n * d) { d *= 2n; exponent++; }
  const scaled = n << 52n, remainder = scaled % d;
  let significand = scaled / d;
  if (2n * remainder > d || (2n * remainder === d && significand % 2n !== 0n)) {
    significand++;
  }
  return sign * Number(significand) * 2 ** (exponent - 52);
}

/** @param {unknown} value @param {(value: unknown) => number} convert @returns {unknown} */
function mapNumbers(value, convert) {
  if (Array.isArray(value) || ArrayBuffer.isView(value)) {
    return Array.from(/** @type {ArrayLike<unknown>} */ (value), x => mapNumbers(x, convert));
  }
  return convert(value);
}

/** @param {unknown} value @returns {number} */
function singleNumber(value) {
  if (typeof value !== "number" || !Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
    bad("number is outside the finite f32 range");
  }
  return Math.fround(value);
}

/** Round every real result, retaining null and record layouts.
 * @param {unknown} value @returns {unknown} */
function singleResult(value) {
  if (value === null) return null;
  if (typeof value === "number") return singleNumber(value);
  if (Array.isArray(value)) return Object.freeze(value.map(singleResult));
  const entries = Object.entries(/** @type {object} */ (value));
  return Object.freeze(Object.fromEntries(entries.map(([k, v]) => [k, singleResult(v)])));
}

/** @param {object} target @param {object} single @param {string} name
 * @param {number[]} counts @param {boolean} f32 @param {boolean} ratio */
function numberForms(target, single, name, counts, f32, ratio) {
  const t = /** @type {Record<string, (...args: never[]) => unknown>} */ (target);
  const s = /** @type {Record<string, (...args: never[]) => unknown>} */ (single);
  const plain = t[name], narrow = s[name];
  /** @param {never[]} args @param {(value: unknown) => number} convert @returns {never[]} */
  const convertArgs = (args, convert) => /** @type {never[]} */ (
    args.map((v, i) => counts.includes(i) ? v : mapNumbers(v, convert)));
  if (f32) t[name + "F32"] = (...args) => singleResult(narrow(...convertArgs(args, singleNumber)));
  if (ratio) t[name + "Ratio"] = (...args) => plain(...convertArgs(args, ratioNumber));
}
