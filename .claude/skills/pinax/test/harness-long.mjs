// harness-long.mjs: the loop's own files past their limit in the copy every world holds, the longest first, as its retro
// is asked about them (D-086).
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const LOOP = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'loop')
export const LOOP_LONG = fs
  .readdirSync(LOOP)
  .filter((f) => f.endsWith('.mjs'))
  .map((f) => ({ path: `.claude/skills/pinax/loop/${f}`, lines: fs.readFileSync(path.join(LOOP, f), 'utf8').split('\n').length - 1, limit: 1500 }))
  .filter((f) => f.lines > f.limit)
  .sort((a, b) => b.lines - a.lines || a.path.localeCompare(b.path))
