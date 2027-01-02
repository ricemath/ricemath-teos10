import { attachNumberForms } from "./number-forms.js";

/** Signed 64-bit integer bounds for Ratio form bigint inputs. */
const I64_MIN = -(1n << 63n);
const I64_MAX = (1n << 63n) - 1n;

/** Status kinds shared with the module; BAD_CALL describes malformed requests. */
export const KIND = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
});

/** A module status with its C argument position and UTF-8 detail. */
export class Teos10Error extends Error {
  /** @override */
  name = "Teos10Error";
  /** @param {number} code @param {string} kindName @param {string} [field] @param {string} [reason] */
  constructor(code, kindName, field = "", reason = "") {
    const detail = [field, reason].filter(Boolean).join(": ");
    super(`${kindName} (code ${code})${detail ? `: ${detail}` : ""}`);
    this.code = code;
    this.kind = code & 255;
    this.kindName = kindName;
    this.position = (code >> 8) - 1;
    this.field = field;
    this.reason = reason;
  }
}

/** Names whose wrapper returns every result, in core field order. */
const vectors = new Set([
  "ct_first_derivatives",
  "ct_first_derivatives_wrt_t",
  "pt_first_derivatives",
  "frazil_ratios_adiabatic",
  "frazil_properties",
  "frazil_properties_potential",
  "ct_freezing_first_derivatives",
  "melting_ice_into_seawater",
]);

/** Count of leading integer order arguments of the functions that take them.
 * @type {Readonly<Record<string, number>>} */
const orderCount = { gibbs: 3, gibbs_ice: 2 };

/** Names whose arguments are lists: they have no uncertain form. */
const vectorOnly = new Set(["n_squared_profile", "turner_profile", "geo_strf_dyn_height_trapz", "geo_strf_montgomery_trapz"]);

/** @type {ReadonlyArray<readonly [string, string, number]>} */
const members = [
  ["entropyIce", "entropy_ice", 2],
  ["enthalpyIce", "enthalpy_ice", 2],
  ["internalEnergyIce", "internal_energy_ice", 2],
  ["cpIce", "cp_ice", 2],
  ["specvolIce", "specvol_ice", 2],
  ["alphaWrtTIce", "alpha_wrt_t_ice", 2],
  ["kappaTIce", "kappa_t_ice", 2],
  ["pt0FromTIce", "pt0_from_t_ice", 2],
  ["kappaIce", "kappa_ice", 2],
  ["soundSpeedIce", "sound_speed_ice", 2],
  ["adiabaticLapseRateIce", "adiabatic_lapse_rate_ice", 2],
  ["pressureCoefficientIce", "pressure_coefficient_ice", 2],
  ["helmholtzEnergyIce", "helmholtz_energy_ice", 2],
  ["chemPotentialWaterIce", "chem_potential_water_ice", 2],
  ["ptFromTIce", "pt_from_t_ice", 3],
  ["tFromPt0Ice", "t_from_pt0_ice", 2],

  ["srFromSp", "sr_from_sp", 1],
  ["spFromSr", "sp_from_sr", 1],
  ["saFromSp", "sa_from_sp", 2],
  ["spFromSa", "sp_from_sa", 2],
  ["ptFromT", "pt_from_t", 4],
  ["pt0FromT", "pt0_from_t", 3],
  ["rhoT", "rho_t", 3],
  ["specvolT", "specvol_t", 3],
  ["alphaWrtT", "alpha_wrt_t", 3],
  ["betaConstT", "beta_const_t", 3],
  ["kappaT", "kappa_t", 3],
  ["kappaConstT", "kappa_const_t", 3],
  ["soundSpeedT", "sound_speed_t", 3],
  ["gibbs", "gibbs", 6],
  ["potEnthalpyFromPt", "pot_enthalpy_from_pt", 2],
  ["ctFromPt", "ct_from_pt", 2],
  ["ptFromCt", "pt_from_ct", 2],
  ["ctFromT", "ct_from_t", 3],
  ["tFromCt", "t_from_ct", 3],
  ["rho", "rho", 3],
  ["specvol", "specvol", 3],
  ["alpha", "alpha", 3],
  ["beta", "beta", 3],
  ["soundSpeed", "sound_speed", 3],
  ["sigma0", "sigma0", 2],
  ["sigma1", "sigma1", 2],
  ["sigma2", "sigma2", 2],
  ["sigma3", "sigma3", 2],
  ["sigma4", "sigma4", 2],
  ["entropyFromPt", "entropy_from_pt", 2],
  ["ptFromEntropy", "pt_from_entropy", 2],
  ["entropyFromCt", "entropy_from_ct", 2],
  ["ctFromEntropy", "ct_from_entropy", 2],
  ["ctFromEnthalpy", "ct_from_enthalpy", 3],
  ["ctFirstDerivatives", "ct_first_derivatives", 2],
  ["ctFirstDerivativesWrtT", "ct_first_derivatives_wrt_t", 3],
  ["ptFirstDerivatives", "pt_first_derivatives", 2],
  ["entropyT", "entropy_t", 3],
  ["enthalpyT", "enthalpy_t", 3],
  ["internalEnergyT", "internal_energy_t", 3],
  ["cpT", "cp_t", 3],
  ["chemPotentialWaterT", "chem_potential_water_t", 3],
  ["chemPotentialRelativeT", "chem_potential_relative_t", 3],
  ["dilutionCoefficientT", "dilution_coefficient_t", 3],
  ["tFreezing", "t_freezing", 2],
  ["ctFreezing", "ct_freezing", 2],
  ["rhoIce", "rho_ice", 2],
  ["nSquared", "n_squared", 7],
  ["gibbsIce", "gibbs_ice", 4],
  ["nSquaredProfile", "n_squared_profile", 4],
  ["coriolis", "coriolis", 1],
  ["geostrophicVelocity", "geostrophic_velocity", 4],
  ["frazilRatiosAdiabatic", "frazil_ratios_adiabatic", 3],
  ["frazilProperties", "frazil_properties", 3],
  ["frazilPropertiesPotential", "frazil_properties_potential", 3],
  ["geoStrfDynHeightTrapz", "geo_strf_dyn_height_trapz", 4],
  ["geoStrfMontgomeryTrapz", "geo_strf_montgomery_trapz", 4],
  ["alphaOnBeta", "alpha_on_beta", 3],
  ["ctFreezingAir", "ct_freezing_air", 3],
  ["ctMaxdensity", "ct_maxdensity", 2],
  ["dynamicEnthalpy", "dynamic_enthalpy", 3],
  ["latentheatMelting", "latentheat_melting", 2],
  ["meltingIceEquilibriumSaCtRatio", "melting_ice_equilibrium_sa_ct_ratio", 2],
  ["meltingIceSaCtRatio", "melting_ice_sa_ct_ratio", 4],
  ["potEnthalpyIceFreezing", "pot_enthalpy_ice_freezing", 2],
  ["pressureFreezingCt", "pressure_freezing_ct", 2],
  ["saFreezingFromCt", "sa_freezing_from_ct", 2],
  ["saFreezingFromT", "sa_freezing_from_t", 2],
  ["saFromRho", "sa_from_rho", 3],
  ["specvolAnomStandard", "specvol_anom_standard", 3],
  ["stabilityRatio", "stability_ratio", 6],
  ["tFreezingAir", "t_freezing_air", 3],
  ["tFreezingDp", "t_freezing_dp", 2],
  ["tFreezingDsa", "t_freezing_dsa", 2],
  ["turnerAngle", "turner_angle", 6],
  ["ctFreezingFirstDerivatives", "ct_freezing_first_derivatives", 2],
  ["meltingIceIntoSeawater", "melting_ice_into_seawater", 5],
  ["turnerProfile", "turner_profile", 3],
];

/**
 * @typedef {WebAssembly.Exports & {
 * memory: WebAssembly.Memory,
 * rm_teos10_wasm_args: (count: number) => number,
 * rm_teos10_wasm_ratio_args: (count: number) => number,
 * rm_teos10_wasm_call: (id: number) => number,
 * rm_teos10_wasm_call_f32: (id: number) => number,
 * rm_teos10_wasm_call_ratio: (id: number) => number,
 * rm_teos10_wasm_call_u: (id: number) => number,
 * rm_teos10_wasm_call_f32_u: (id: number) => number,
 * rm_teos10_wasm_text_ptr: () => number,
 * rm_teos10_wasm_text_len: () => number,
 * rm_teos10_wasm_result_len: () => number,
 * rm_teos10_wasm_result_ptr: () => number,
 * rm_teos10_wasm_detail_ptr: () => number,
 * rm_teos10_wasm_function_count: () => number,
 * rm_teos10_wasm_function_name: (id: number) => number,
 * rm_teos10_wasm_kind_name: (code: number) => number,
 * rm_teos10_wasm_version: () => number,
 * rm_teos10_wasm_bulk_args: (count: number) => number,
 * rm_teos10_wasm_bulk_call: (id: number, rows: number, constants: number) => number,
 * rm_teos10_wasm_bulk_inputs: (id: number) => number,
 * rm_teos10_wasm_bulk_out_ptr: () => number,
 * rm_teos10_wasm_bulk_status_ptr: () => number,
 * rm_teos10_wasm_stats_args: (count: number) => number,
 * rm_teos10_wasm_bulk_call_stats: (id: number, rows: number, constants: number, store: number, limits: number, bins: number, groups: number) => number,
 * rm_teos10_wasm_stats_out_ptr: () => number,
 * rm_teos10_wasm_stats_out_len: () => number,
 * rm_teos10_wasm_stats_merge_args: (count: number) => number,
 * rm_teos10_wasm_stats_merge: (limits: number, bins: number, groups: number) => number
 * }} Abi
 */

/** File name of the module that the npm package ships next to this file. */
const packagedFile = "teos10.wasm";

/**
 * Read the packaged module: the file system for a file: URL (Node), fetch otherwise.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(packagedFile, import.meta.url);
  if (url.protocol === "file:") {
    // Variable specifiers keep the browser bundle and the type check free of Node modules.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate caller-provided bytes or a compiled module, with no imports.
 * With no argument, load the module packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<import('./teos10.js').Teos10>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  // Instantiation returns an instance for a module, or a record for bytes.
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (await WebAssembly.instantiate(source, {})).instance;
  const exports = /** @type {Abi} */ (instance.exports);
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [length] @returns {string} */
  function text(address, length) {
    const bytes = new Uint8Array(exports.memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_teos10_wasm_function_count() },
    (_, id) => text(exports.rm_teos10_wasm_function_name(id)),
  ));
  /** @param {number} code @param {string} field @param {string} reason */
  function error(code, field, reason) {
    return new Teos10Error(code, text(exports.rm_teos10_wasm_kind_name(code)), field, reason);
  }
  /** @param {boolean} single @returns {import('./teos10.js').Functions} */
  function functions(single) {
    /** @param {string} name @param {number[]} args @returns {Float64Array} */
    function call(name, args) {
      const id = functionNames.indexOf(name);
      if (id < 0 || !Array.isArray(args) || args.some(value => typeof value !== "number")) {
        throw error(KIND.BAD_CALL, "", "unknown function name or invalid arguments");
      }
      return run(id, args);
    }
    /** @param {number} id @param {number[]} args @returns {Float64Array} */
    function run(id, args) {
      const address = exports.rm_teos10_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const code = single ? exports.rm_teos10_wasm_call_f32(id) : exports.rm_teos10_wasm_call(id);
      return finish(code);
    }
    /** @param {string} name @param {number[]} args @returns {Float64Array} */
    function runF32(name, args) {
      const id = functionNames.indexOf(name);
      if (id < 0) throw error(KIND.BAD_CALL, "", "unknown function name");
      const address = exports.rm_teos10_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      return finish(exports.rm_teos10_wasm_call_f32(id));
    }
    /** @param {bigint} v @returns {bigint} */
    function checkI64(v) {
      if (v < I64_MIN || v > I64_MAX) {
        throw error(KIND.INVALID_INPUT, "", "integer must fit in a signed 64-bit integer");
      }
      return v;
    }
    /** @param {string} name @param {number} orders @param {unknown[]} args @returns {Float64Array} */
    function runRatio(name, orders, args) {
      const id = functionNames.indexOf(name);
      if (id < 0) throw error(KIND.BAD_CALL, "", "unknown function name");
      /** @type {bigint[]} */
      const triples = [];
      for (let i = 0; i < args.length; i += 1) {
        const arg = args[i];
        if (i < orders) {
          if (typeof arg !== "number" || !Number.isInteger(arg) || arg < 0 || arg > 255) {
            throw error(KIND.BAD_CALL, "", "orders must be whole numbers from 0 to 255");
          }
          triples.push(2n, BigInt(arg), 1n);
        } else if (typeof arg === "bigint") {
          triples.push(0n, checkI64(arg), 1n);
        } else if (arg !== null && typeof arg === "object") {
          const { num, den } = /** @type {{ num?: unknown, den?: unknown }} */ (arg);
          if (typeof num !== "bigint" || typeof den !== "bigint") {
            throw error(KIND.BAD_CALL, "", "ratio requires bigint num and den");
          }
          triples.push(1n, checkI64(num), checkI64(den));
        } else {
          throw error(KIND.BAD_CALL, "", "ratio form requires bigint or { num, den }");
        }
      }
      const address = exports.rm_teos10_wasm_ratio_args(triples.length);
      new BigInt64Array(exports.memory.buffer, address, triples.length).set(triples);
      return finish(exports.rm_teos10_wasm_call_ratio(id));
    }
    /** @param {number} code @returns {Float64Array} */
    function finish(code) {
      if (code !== KIND.OK) {
        const detail = exports.rm_teos10_wasm_detail_ptr();
        const field = text(detail + 48, 32);
        const reason = text(detail + 80, 128);
        throw error(code, field, reason);
      }
      const length = exports.rm_teos10_wasm_result_len();
      const pointer = exports.rm_teos10_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
    }
    /**
     * Run a function on inputs of which some are { value, stdDev } records.
     * @param {string} name @param {unknown[]} args
     * @returns {Record<string, unknown>}
     */
    function measured(name, args) {
      const id = functionNames.indexOf(name);
      const orders = orderCount[name] ?? 0;
      const uncertainKind = (/** @type {number} */ at, /** @type {string} */ reason) =>
        error(KIND.BAD_CALL, `arg${at}`, reason);
      const values = [];
      const devs = [];
      for (const [at, arg] of args.entries()) {
        if (typeof arg === "number") {
          if (at < orders) values.push(arg);
          else { values.push(arg); devs.push(0); }
        } else if (at >= orders && arg !== null && typeof arg === "object") {
          if (/** @type {{ constructor?: { name?: string } }} */ (arg).constructor?.name === "Uncertain") {
            throw uncertainKind(at, "an Uncertain object loses its correlations: pass { value, stdDev } records");
          }
          const { value, stdDev } = /** @type {{ value?: unknown, stdDev?: unknown }} */ (arg);
          if (typeof value !== "number" || typeof stdDev !== "number") {
            throw uncertainKind(at, "a record needs the numbers value and stdDev");
          }
          values.push(value);
          devs.push(stdDev);
        } else {
          throw error(KIND.BAD_CALL, "", "unknown function name or invalid arguments");
        }
      }
      if (vectorOnly.has(name)) throw error(KIND.BAD_CALL, "", "this function has no uncertain form");
      const list = [...values, ...devs];
      const address = exports.rm_teos10_wasm_args(list.length);
      new Float64Array(exports.memory.buffer, address, list.length).set(list);
      /** @type {Float64Array} */
      let numbers;
      try {
        numbers = finish(single ? exports.rm_teos10_wasm_call_f32_u(id) : exports.rm_teos10_wasm_call_u(id));
      } catch (e) {
        if (e instanceof Teos10Error && (e.field === "std_dev" || e.reason.includes("std_dev"))) {
          throw new Teos10Error(e.code, e.kindName, e.field === "std_dev" ? "stdDev" : e.field,
            e.reason.replaceAll("std_dev", "stdDev"));
        }
        throw e;
      }
      const lines = text(exports.rm_teos10_wasm_text_ptr(), exports.rm_teos10_wasm_text_len()).split("\n");
      const names = lines[0].split(",");
      const width = 3 + names.length;
      const outputs = numbers.length / width;
      /** @type {string[]} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      const value = [];
      const stdDev = [];
      const gradient = [];
      for (let k = 0; k < outputs; k += 1) {
        const row = numbers.subarray(k * width, (k + 1) * width);
        const note = row[2];
        const label = outputs === 1 ? "value" : String(k);
        if (note === 2) {
          unavailable[label] = lines[k + 1] || "the standard deviation is not available";
          value.push(null); stdDev.push(null); gradient.push(null);
          continue;
        }
        if (note !== 0) {
          const input = names[(note >> 8) - 1];
          const warning = input === undefined ? "near_limit" : `near_limit: ${input}`;
          if (!warnings.includes(warning)) warnings.push(warning);
        }
        value.push(row[0]); stdDev.push(row[1]); gradient.push(Array.from(row.subarray(3)));
      }
      for (const warning of warnings) console.warn(warning);
      return outputs === 1
        ? { value: value[0], stdDev: stdDev[0], gradient: gradient[0], warnings, unavailable }
        : { value, stdDev, gradient, warnings, unavailable };
    }
    /** @type {Record<string, unknown>} */
    const result = { call };
    for (const [member, name, count] of members) {
      result[member] = /** @param {...unknown} args */ (...args) => {
        if (args.length !== count) throw error(KIND.BAD_CALL, "", "wrong argument count");
        if (name.startsWith("geo_strf_")) {
          const [sa, ct, p, pRef] = /** @type {[ArrayLike<number>, ArrayLike<number>, ArrayLike<number>, number]} */ (args);
          if (sa.length !== ct.length || sa.length !== p.length) {
            throw error(KIND.BAD_CALL, "", "profile needs three equal lists");
          }
          return call(name, [pRef, ...Array.from(sa), ...Array.from(ct), ...Array.from(p)]);
        }
        if (name === "turner_profile") {
          const [sa, ct, p] = /** @type {[ArrayLike<number>, ArrayLike<number>, ArrayLike<number>]} */ (args);
          if (sa.length !== ct.length || sa.length !== p.length) {
            throw error(KIND.BAD_CALL, "", "profile needs three equal lists");
          }
          const values = call(name, [...Array.from(sa), ...Array.from(ct), ...Array.from(p)]);
          const n = Math.max(sa.length - 1, 0);
          return { tu: values.slice(0, n), rsubrho: values.slice(n, 2 * n), pMid: values.slice(2 * n) };
        }
        if (name !== "n_squared_profile") {
          // A record is looked for only after the plain path finds an argument that is no number.
          for (let at = 0; at < args.length; at += 1) {
            if (typeof args[at] !== "number") return measured(name, args);
          }
          const values = run(functionNames.indexOf(name), /** @type {number[]} */ (args));
          return vectors.has(name) ? Array.from(values) : values[0];
        }
        const [sa, ct, p, grav] = /** @type {[ArrayLike<number>, ArrayLike<number>, ArrayLike<number>, number]} */ (args);
        if (sa.length !== ct.length || sa.length !== p.length) {
          throw error(KIND.BAD_CALL, "", "profile needs three equal lists");
        }
        const values = call(name, [grav, ...Array.from(sa), ...Array.from(ct), ...Array.from(p)]);
        const n = sa.length - 1;
        return { n2: values.slice(0, n), pMid: values.slice(n) };
      };
    }
    attachNumberForms(result, {
      runF32,
      runRatio,
      badCall: reason => error(KIND.BAD_CALL, "", reason),
    });
    /**
     * One call for a whole column: the loop is inside the module. A column of length 1 is used
     * for every row. A bad row has NaN and a status code 1 to 3; the good rows have status 0.
     * A last argument that is an options object asks for statistics (see `BulkOptions`); the
     * module calculates them. A call with no options object is the call of before.
     * @param {string} name @param {...(ArrayLike<number> | import('./teos10.js').BulkOptions)} columns
     * @returns {import('./teos10.js').BulkResult}
     */
    result.bulk = (name, ...columns) => {
      const last = columns[columns.length - 1];
      const options = /** @type {import('./teos10.js').BulkOptions | undefined} */ (
        last !== undefined && typeof last === "object" && !("length" in last) ? columns.pop() : undefined
      );
      const cols = /** @type {ArrayLike<number>[]} */ (columns);
      const id = functionNames.indexOf(name);
      const inputs = id < 0 ? -1 : exports.rm_teos10_wasm_bulk_inputs(id);
      if (single || inputs < 0) throw error(KIND.BAD_CALL, "", "no bulk call for this function");
      if (cols.length !== inputs) throw error(KIND.BAD_CALL, "", "wrong number of columns");
      const rows = cols.reduce((n, c) => (c.length === 1 ? n : c.length), 1);
      let constants = 0;
      let total = 0;
      for (const [k, c] of cols.entries()) {
        if (c.length === 1 && rows !== 1) constants |= 1 << k;
        else if (c.length !== rows) throw error(KIND.BAD_CALL, "", "columns need one length or length 1");
        total += constants >> k & 1 ? 1 : rows;
      }
      const address = exports.rm_teos10_wasm_bulk_args(total);
      let at = 0;
      for (const [k, c] of cols.entries()) {
        const n = constants >> k & 1 ? 1 : rows;
        new Float64Array(exports.memory.buffer, address + 8 * at, n).set(c);
        at += n;
      }
      if (options?.statistics) return bulkStatistics(id, rows, constants, options);
      const code = exports.rm_teos10_wasm_bulk_call(id, rows, constants);
      if (code !== KIND.OK) throw error(code, "", "bulk call failed");
      return {
        values: new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_teos10_wasm_bulk_out_ptr(), rows)),
        status: new Int32Array(new Int32Array(exports.memory.buffer, exports.rm_teos10_wasm_bulk_status_ptr(), rows)),
      };
    }
    attachNumberForms(result, {
      runF32,
      runRatio,
      badCall: reason => error(KIND.BAD_CALL, "", reason),
    });;
    /**
     * Joins two statistics results of equal limits, histogram edges and group count: the module
     * adds them. The result equals the statistics of the two inputs joined (first part first).
     * @param {import('./teos10.js').BulkStatistics} a @param {import('./teos10.js').BulkStatistics} b
     * @returns {import('./teos10.js').BulkStatistics}
     */
    result.mergeBulkStatistics = (a, b) => {
      const [x, y] = [raw.get(a), raw.get(b)];
      if (!x || !y) throw error(KIND.BAD_CALL, "", "not a statistics result of the bulk call");
      /** @type {[number, number, number]} */
      const shape = [x.limits, x.bins, x.groups];
      if (shape.some((n, i) => n !== [y.limits, y.bins, y.groups][i])) {
        throw error(KIND.BAD_CALL, "", "statistics need the same limits, histogram and groups");
      }
      const words = x.words.byteLength / 8;
      const address = exports.rm_teos10_wasm_stats_merge_args(2 * words);
      new Uint8Array(exports.memory.buffer, address, 16 * words).set(new Uint8Array(x.words), 0);
      new Uint8Array(exports.memory.buffer, address + 8 * words, 8 * words).set(new Uint8Array(y.words));
      const code = exports.rm_teos10_wasm_stats_merge(...shape);
      if (code !== KIND.OK) throw error(KIND.BAD_CALL, "", `statistics merge failed (code ${code})`);
      return readStatistics(x.limits, x.bins, x.groups, a.nextRow > b.nextRow ? a.nextRow : b.nextRow);
    };
    /** The words of each statistics result, for the merge. @type {WeakMap<object, {words: ArrayBuffer, limits: number, bins: number, groups: number}>} */
    const raw = new WeakMap();
    /** @param {number} limits @param {number} bins @param {number} groups @param {number} nextRow */
    function readStatistics(limits, bins, groups, nextRow) {
      const length = exports.rm_teos10_wasm_stats_out_len();
      const address = exports.rm_teos10_wasm_stats_out_ptr();
      const words = exports.memory.buffer.slice(address, address + 8 * length);
      const [u, f] = [new BigUint64Array(words), new Float64Array(words)];
      /** @param {number} at */
      const summary = at => {
        const count = Number(u[at]);
        return {
          count, failed: Number(u[at + 1]), mean: count > 0 ? f[at + 2] : NaN, m2: f[at + 3],
          variance: count > 1 ? f[at + 3] / (count - 1) : NaN,
          min: count > 0 ? { row: Number(u[at + 4]), value: f[at + 5] } : null,
          max: count > 0 ? { row: Number(u[at + 6]), value: f[at + 7] } : null,
        };
      };
      let at = 8;
      const limitList = Array.from({ length: limits }, (_, i) => ({
        limit: f[at + 3 * i], below: Number(u[at + 3 * i + 1]), atOrAbove: Number(u[at + 3 * i + 2]),
      }));
      at += 3 * limits;
      let histogram = null;
      if (bins > 0) {
        histogram = { low: f[at], high: f[at + 1], below: Number(u[at + 2]), above: Number(u[at + 3]),
          counts: Array.from({ length: bins }, (_, i) => Number(u[at + 4 + i])) };
        at += 4 + bins;
      }
      const groupList = Array.from({ length: groups }, (_, i) => summary(at + 8 * i));
      const stats = { ...summary(0), limits: limitList, histogram, groups: groupList, nextRow };
      raw.set(stats, { words, limits, bins, groups });
      return stats;
    }
    /** @param {number} id @param {number} rows @param {number} constants @param {import('./teos10.js').BulkOptions} options */
    function bulkStatistics(id, rows, constants, options) {
      // The caller enters this helper only when options.statistics is present.
      const o = /** @type {import('./teos10.js').BulkStatisticsRequest} */ (
        options.statistics === true ? {} : options.statistics
      );
      const limits = Float64Array.from(o.limits ?? []);
      const h = o.histogram;
      const bins = h ? h.bins : 0;
      const g = o.groups ?? [];
      const firstRow = o.firstRow ?? 0;
      if (!Number.isInteger(bins) || bins < 0 || !Number.isInteger(firstRow) || firstRow < 0) {
        throw error(KIND.BAD_CALL, "", "histogram bins and firstRow must be whole numbers");
      }
      const address = exports.rm_teos10_wasm_stats_args(3 + limits.length + g.length);
      const f = new Float64Array(exports.memory.buffer, address, 3 + limits.length);
      const u = new BigUint64Array(exports.memory.buffer, address, 3 + limits.length + g.length);
      u[0] = BigInt(firstRow);
      f[1] = h ? h.low : 0;
      f[2] = h ? h.high : 1;
      f.set(limits, 3);
      for (const [i, id2] of Array.from(g).entries()) u[3 + limits.length + i] = BigInt(id2);
      const store = options.values === false ? 0 : 1;
      const groups = o.groupCount ?? 0;
      const code = exports.rm_teos10_wasm_bulk_call_stats(id, rows, constants, store, limits.length, bins, groups);
      if (code !== KIND.OK) throw error(KIND.BAD_CALL, "", `bulk call with statistics failed (code ${code})`);
      const statistics = readStatistics(limits.length, bins, groups, firstRow + rows);
      return {
        values: store ? new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_teos10_wasm_bulk_out_ptr(), rows)) : new Float64Array(0),
        status: store ? new Int32Array(new Int32Array(exports.memory.buffer, exports.rm_teos10_wasm_bulk_status_ptr(), rows)) : new Int32Array(0),
        statistics,
      };
    }
    attachNumberForms(result, {
      runF32,
      runRatio,
      badCall: reason => error(KIND.BAD_CALL, "", reason),
    });
    return /** @type {import('./teos10.js').Functions} */ (/** @type {unknown} */ (result));
  }
  return { version: text(exports.rm_teos10_wasm_version()), exports, functionNames,
    f64: functions(false), f32: functions(true) };
}
