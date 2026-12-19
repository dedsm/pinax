#!/usr/bin/env node
// guard.mjs: the read guard of the loop's sessions (EP16's AC89, P19). A PreToolUse hook that the feat and review
// skills and the reviewers' agent declare in their frontmatter, so it binds a builder and the reviewers it starts and
// never a session David starts outside the loop (a project setting would bind those too). It refuses reading a file
// past the config's bounds.file whole, by the Read tool without a range or by a shell command that prints it whole,
// with its remedy: search it, then read the range. A ranged read passes, the one Edit needs before it among them, and
// so do the loop's own records a step reads whole (the facts file, a reviewer's or the proposer's brief), but not the
// loop's copy of its scripts under them. Claude Code gives the call as JSON on standard input; exit 2 refuses it, its
// reason on standard error. It fails open: a call it cannot read is the tool's to judge.
//
// It runs as the checkout has it, never through loop.mjs: it judges no change, and a hook runs on every tool call, too
// often for origin/main's copy to be taken each time.
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))

// The shell's programs that print a file whole, past wrappers that run another (rtk's own reader is `rtk read`).
const PRINTERS = new Set(['cat', 'bat', 'batcat', 'less', 'more', 'nl', 'tac'])
const WRAPPERS = new Set(['rtk', 'env', 'command', 'exec', 'time', 'nice', 'nohup'])
// Files Read shows as what they are, never as lines to range over.
const BINARY = /\.(png|jpe?g|gif|webp|bmp|ico|pdf)$/i

// A shell command's words, quotes removed. No shell parser is vendored, and the guard needs only the words of the plain
// commands builders run (`cat <file>`, `cd <dir> && cat <file>`): anything else (a substitution, a glob, a variable)
// names no file it can find, and passes.
const wordsOf = (text) => [...text.matchAll(/'([^']*)'|"((?:[^"\\]|\\.)*)"|(\S+)/g)].map((m) => m[1] ?? m[2] ?? m[3])

// rtk read's flags that bound what it prints (`rtk read --help`), and those that take a value without bounding it.
const RTK_RANGES = /^(-m|--max-lines|--head-lines|--tail-lines)(=|$)/
const RTK_VALUED = new Set(['-l', '--level'])
// What `rtk read <args>` prints whole: its files, unless a flag bounds it.
const rtkFiles = (args) => {
  if (args.some((w) => RTK_RANGES.test(w))) return []
  return args.filter((w, i) => !w.startsWith('-') && !RTK_VALUED.has(args[i - 1]))
}

// The files a shell command prints whole, each an absolute path or a blob `git show <rev>:<path>` names ({ dir, blob }):
// of each pipeline, its last stage, unless it writes to a file.
const printed = (command, cwd) => {
  const out = []
  let dir = cwd
  for (const statement of String(command).replace(/\\\n/g, ' ').split(/&&|\|\||;|\n/)) {
    const stages = statement.split(/\|/)
    const first = wordsOf(stages[0].trim())
    if (stages.length === 1 && first[0] === 'cd' && first[1]) {
      dir = path.resolve(dir, first[1])
      continue
    }
    const last = stages[stages.length - 1]
    if (/(^|[^0-9])>/.test(last)) continue
    let words = wordsOf(last.trim())
    while (words.length && (/^[A-Za-z_][A-Za-z0-9_]*=/.test(words[0]) || (WRAPPERS.has(path.basename(words[0])) && !(words[0] === 'rtk' && words[1] === 'read')))) {
      words = words.slice(1)
    }
    const name = path.basename(words[0] || '')
    if (name === 'git' && words[1] === 'show') {
      out.push(...words.slice(2).filter((w) => !w.startsWith('-') && /^[^:]*:./.test(w)).map((blob) => ({ dir, blob })))
      continue
    }
    // A printer's flags never bound what it prints.
    const files = name === 'rtk' && words[1] === 'read' ? rtkFiles(words.slice(2)) : PRINTERS.has(name) ? words.slice(1).filter((w) => !w.startsWith('-')) : []
    out.push(...files.map((f) => path.resolve(dir, f)))
  }
  return out
}

const configOf = () => {
  try {
    return JSON.parse(fs.readFileSync(path.join(HERE, 'config.json'), 'utf8'))
  } catch {
    return {}
  }
}

const main = () => {
  let call
  try {
    call = JSON.parse(fs.readFileSync(0, 'utf8'))
  } catch {
    return 0
  }
  const cfg = configOf()
  const bound = cfg.bounds?.file ?? 32768
  const root = cfg.home ? path.resolve(HERE, path.relative(cfg.home, '.')) : process.env.CLAUDE_PROJECT_DIR || process.cwd()
  const records = path.resolve(root, cfg.records || 'tmp/loop')
  const cwd = call.cwd || process.cwd()
  const input = call.tool_input || {}
  let files = []
  let how = ''
  if (call.tool_name === 'Read' && input.file_path) {
    if (input.offset !== undefined || input.limit !== undefined || input.pages !== undefined || BINARY.test(input.file_path)) return 0
    files = [path.resolve(cwd, String(input.file_path))]
    how = 'Read with offset and limit'
  } else if (call.tool_name === 'Bash' && input.command) {
    files = printed(input.command, cwd)
    how = "sed -n '<from>,<to>p' <file>, or Read with offset and limit"
  }
  for (const file of files) {
    if (typeof file === 'object') {
      // A blob's size from git, asked only when a command shows one.
      const asked = spawnSync('git', ['cat-file', '-s', file.blob], { cwd: file.dir, encoding: 'utf8' })
      const size = Number(asked.status === 0 ? asked.stdout.trim() : NaN)
      if (!(size > bound)) continue
      return refused(file.blob, size, bound, "git show <rev>:<file> | sed -n '<from>,<to>p'")
    }
    // The loop's records a step reads whole, never the loop's copy of its own scripts among them.
    const own = path.relative(records, file)
    if (!own.startsWith('..') && !path.isAbsolute(own) && own.split(path.sep)[0] !== 'loop') continue
    let size
    try {
      const st = fs.statSync(file)
      if (!st.isFile()) continue
      size = st.size
    } catch {
      continue
    }
    if (size <= bound) continue
    return refused(path.relative(root, file).startsWith('..') ? file : path.relative(root, file), size, bound, how)
  }
  return 0
}

const refused = (shown, size, bound, how) => {
  process.stderr.write(
    `the loop's read guard: ${shown} is ${Math.round(size / 1024)} KB, past the ${Math.round(bound / 1024)} KB a whole read may take in the loop's sessions, ` +
      `and a whole read rides every later request: search it first (Grep, or grep -n), then read the range you need (${how}).\n`,
  )
  return 2
}

process.exit(main())
