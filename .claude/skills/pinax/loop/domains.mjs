// domains.mjs: the check that keeps the domain map true (sdlc.domains, AC24): every file of the project belongs to a
// domain, derived from the code where its layout says it (each module, each pack) or declared in the config. Run as
// the tree has it, never from origin/main: `loop.mjs domains [--walk] [ignored folder…]` from the project's root
// prints each file in no domain and exits 1 when there is one. --walk lists the files by walking the tree, for a
// check's copy, which git does not know; the folders named are left out as the runner's {ignored} are.
//
// `loop.mjs domains --touches <file>` judges Touches entries instead (AC36): the file a JSON list of them, it prints
// each that names no domain of the map, as brief would find it a gap, and exits 1 when there is one. The epic tests
// hand it every open story's entries, so a gap is found when the epic is written, not when its story is briefed.
import fs from 'node:fs'
import path from 'node:path'
import { config, domains as mapOf, files, inNoDomain, options, refuse, touchedAll } from './lib.mjs'

// The project's own copy of the loop's config, where the map it checks is declared; the loop's own beside it else.
const COPY = path.join('.claude', 'skills', 'pinax', 'loop', 'config.json')

export const domains = async (args) => {
  const { positional, opts } = options(args, ['walk'])
  const root = process.cwd()
  const own = path.join(root, COPY)
  const cfg = fs.existsSync(own) ? JSON.parse(fs.readFileSync(own, 'utf8')) : config()
  const ignored = positional.flatMap((p) => p.split(/\s+/)).filter(Boolean)
  const list = files(root, cfg, { walk: Boolean(opts.walk), ignored })
  const map = mapOf(cfg, list)
  if (opts.touches !== undefined) {
    let entries
    try {
      entries = JSON.parse(fs.readFileSync(opts.touches, 'utf8'))
    } catch (e) {
      refuse(`--touches ${opts.touches}: no JSON list of Touches entries there (${e.message})`)
    }
    if (!Array.isArray(entries)) refuse(`--touches ${opts.touches}: give a JSON list of Touches entries`)
    const unnamed = entries.filter((entry) => !touchedAll(map, String(entry)).length)
    const text = unnamed.length
      ? `${unnamed.length} Touches entr${unnamed.length > 1 ? 'ies name' : 'y names'} no domain of the loop's map: start each with a domain's name or alias (packs/sdlc/loop/config.json, domains):\n${unnamed.map((e) => `  ${e}`).join('\n')}`
      : `every one of ${entries.length} Touches entries names a domain`
    return { status: unnamed.length ? 1 : 0, data: { entries: entries.length, unnamed }, text }
  }
  const loose = inNoDomain(map, list)
  const text = loose.length
    ? `${loose.length} file(s) in no domain: name each in a domain of the loop's config (domains.declared), or move it:\n${loose.map((f) => `  ${f}`).join('\n')}`
    : `every one of ${list.length} files is in a domain (${map.length} domains)`
  return { status: loose.length ? 1 : 0, data: { files: list.length, domains: map.map((d) => d.name), loose }, text }
}
