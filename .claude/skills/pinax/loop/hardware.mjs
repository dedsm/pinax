// hardware.mjs: what says which hardware a machine is (its processor's model, its power state, its clock), told in a
// field or in a sentence, which no record of the loop's holds (D-037). A file of its own because records.mjs leaves the
// loop's own words in place, a word its code holds: these are what processors are called, never the loop's.

// ---- As fields ----

// What a record keeps of a machine: its identity, its system, its core count (its kind is the three), its load and the
// identity of its power state (records.mjs powerStateOf). `speed` is a field of the records from before, which divided
// their CPU by it: it says no hardware, so those stand as they are. Anything else a check comes to measure of one stays
// off the records until it is named here.
const KEPT = new Set(['id', 'os', 'arch', 'cores', 'kind', 'load', 'state', 'speed'])
// A power state's identity, the one form its field may have.
export const POWER_STATE = /^power-[0-9a-f]{16}$/
const NAMED = { cpu: 'a processor model', power: 'a power state', governor: 'a power state', clock_mhz: 'a clock' }
// What a field says of a machine that no record holds, `key` in the object `parent` names; null for any other. A
// number called `cpu` is CPU seconds.
export const detailOf = (key, value, parent) => {
  if (parent === 'machine' && key === 'state') return POWER_STATE.test(value) ? null : NAMED.power
  if (parent === 'machine') return KEPT.has(key) ? null : NAMED[key] || 'a detail of the machine'
  if (key === 'cpu') return typeof value === 'string' ? NAMED.cpu : null
  if (key === 'power') return value && typeof value === 'object' ? NAMED.power : null
  return Object.hasOwn(NAMED, key) ? NAMED[key] : null
}

// ---- In a sentence ----

const R = '(?:\\s?\\((?:R|TM|C)\\)|[®™])*'
const FAMILY = [
  '(?:Ryzen|EPYC|Threadripper|Athlon|Opteron|Xeon|Pentium|Celeron|Snapdragon|Oryon|Kryo|Graviton\\d*|Altra|Neoverse|Cortex|Loongson)(?!\\p{L})',
  `Core(?=${R}\\s+(?:i[3579]\\b|Ultra\\b|m[357]\\b)|\\s?\\((?:R|TM)\\))`,
  'Apple\\s+M\\d+',
  // The short names no other thing shares; an `M3` alone could be anything.
  'i[3579][\\s_-](?=[A-Z\\d]{0,6}\\d\\d)[A-Z\\d]{3,10}(?![\\p{L}\\p{N}])|Ultra\\s+[579]\\s+\\d{3}[A-Z]{0,2}(?![\\p{L}\\p{N}])|M[1-9]\\s+(?:Pro|Max|Ultra)(?![\\p{L}\\p{N}])',
  // A model that names no family (`Intel(R) N100`, `Intel(R) CPU 0000`): the maker, then a word with a digit in it.
  `(?:AMD|Intel)${R}(?=\\s+(?:CPU\\s+|Processor\\s+)?[A-Z]{0,3}-?\\d)`,
].join('|')
// The words a model goes on with after its family; a core count said beside it (`8 cores`) is none of them.
const REST = `(?:${R}(?:[\\s_-]+|(?<=\\)))(?!\\d+\\s+(?:physical\\s+|logical\\s+)?(?:cores?|threads?|CPUs?)\\b|\\d+(?:[.,]\\d+)?\\s?[GM]Hz)(?:(?:AI|PRO|Max|Ultra|HX|HS|Gold|Silver|Platinum|Bronze|Plus|Elite|Extreme|Duo|Quad|X|CPU|APU|Processor|Radeon|Graphics|w/|with(?=\\s+Radeon))(?![\\p{L}\\p{N}])|\\(Virtual\\)|[A-Z]{0,3}\\d[\\w+-]*))*`
const processorRe = (start) => new RegExp(`${start}(?:Genuine\\s+)?(?:(?:AMD|Intel|Qualcomm|Ampere|AWS|ARM)${R}\\s+)?(?:${FAMILY})${REST}`, 'giu')
// The words of a machine's own model that name it apart from its family: none every model could have.
const COMMON = /^(?:amd|intel|apple|qualcomm|ampere|genuine|processor|cores?|\d+-core|virtual|version|with|graphics|unknown|gold|silver|platinum|bronze|elite|extreme|ultra|plus|common|generic|model)$/i
const quoted = (s) => s.replace(/[.*+?^${}()|[\]\\/]/g, '\\$&')
const modelsRe = (start, all) => (all.length ? new RegExp(`${start}(?:${[...new Set(all)].sort((a, b) => b.length - a.length).map((w) => quoted(w).replace(/\s+/g, '\\s+')).join('|')})(?![\\p{L}\\p{N}])`, 'giu') : null)
// The models known by name, whole, and those words of theirs.
const ownRes = (start, models) => {
  const words = (model) => model.split(/[^\p{L}\p{N}-]+/u).filter((w) => w.length > 3 && /\p{L}/u.test(w) && !COMMON.test(w))
  const named = models.map((m) => m.trim()).filter((m) => words(m).length)
  return [modelsRe(start, named), modelsRe(start, named.flatMap(words))]
}
// The governors and the platform profiles the system names; those that are words of any sentence only beside what they are.
const ALONE = 'powersave|schedutil|ondemand|balanced-performance|low-power|power-saver|max-power'
const VALUE = `(?:${ALONE}|(?:low|max)[\\s_]power|power[\\s_]saver|balanced[\\s_]performance|performance|conservative|userspace|balanced|quiet|cool|custom)`
const powerRe = (start) =>
  new RegExp(
    `${start}(?:(?:governor|profile|power\\s+state)[^\\p{L}\\p{N}]{1,6}(?:(?:is|was|set\\s+to|at|of)\\s+["']?)?${VALUE}|${VALUE}["']?\\s+(?:(?:CPU|power|platform|scaling)\\s+){0,2}(?:governor|profile)|(?:${ALONE}))(?![\\p{L}\\p{N}])`,
    'giu',
  )
// The number before its unit, or after it, as a field (`"clock_mhz": 1`) and the system's own files (`cpu MHz : 1`) have it.
const CLOCK = /(?<!\d)\d{1,9}(?:[.,]\d{1,9})?[\s_-]?[KMG]Hz(?![\p{L}\p{N}])/giu
const CLOCK_AFTER = /(?<![\p{L}\p{N}])[KMG]Hz(?:[\s"':=]|\\[tn"']?){1,40}\d{1,9}(?:[.,]\d{1,9})?(?![\p{L}\p{N}])/giu

// The passes that take them out of a text, each what it takes and how, `start` the pattern of where a word may start
// and `models` the processors known by name: this machine's, and those the record names.
export const hardwarePasses = (start, models, marks) => {
  const [whole, words] = ownRes(start, models)
  const [processor, power] = [processorRe(start), powerRe(start)]
  return [
    [NAMED.cpu, (text) => [whole, processor, words].reduce((out, re) => (re ? out.replace(re, marks.processor) : out), text)],
    [NAMED.power, (text) => text.replace(power, marks.power)],
    [NAMED.clock_mhz, (text) => text.replace(CLOCK, marks.clock).replace(CLOCK_AFTER, marks.clock)],
  ]
}
