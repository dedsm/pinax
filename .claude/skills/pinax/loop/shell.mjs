// shell.mjs: what a shell command an agent ran is: its kind, whether it only reads and how long it slept, as the tally reads
// a transcript, and every program it runs, each with its kind, as the driver's figures (driver.mjs) do.
import { spawnSync } from 'node:child_process'
import path from 'node:path'
import { fault, top } from './lib.mjs'

// The shell commands that read facts a script could give, by kind.
const SHELL_READS = new Set([
  'cat', 'head', 'tail', 'sed', 'awk', 'grep', 'rg', 'find', 'ls', 'wc', 'tree', 'jq', 'less', 'stat', 'file', 'diff',
  'git show', 'git diff', 'git log', 'git status', 'git blame', 'git ls-files', 'git ls-tree', 'git grep',
  'git rev-parse', 'git cat-file', 'rtk read',
])
// The words that only wrap a command, and the commands whose kind is their first argument too.
const WRAPPERS = new Set(['rtk', 'bypass', 'env', 'command', 'exec', 'time', 'nice'])
const WITH_SUB = new Set(['git', 'dev', 'cargo', 'nix', 'npm', 'npx', 'gh'])

// A shell command's kind: its program, past any `cd …`, variables and wrappers, with its subcommand for git and the
// launchers, and the script (and the loop's step) for node and python. rtk wraps a command, but `rtk read <file>` is
// rtk's own file reader: its kind is `rtk read`, a read (EP16's AC10), never the shell's `read`.
export const shellKind = (command) => {
  const segments = String(command || '')
    .replace(/\\\n/g, ' ')
    .split(/&&|\|\||;|\||\n/)
    .map((s) => s.trim())
    .filter((s) => s && !s.startsWith('#'))
  const bare = (s) => /^cd(\s|$)/.test(s) || s.split(/\s+/).every((w) => /^[A-Za-z_][A-Za-z0-9_]*=/.test(w))
  const first = segments.find((s) => !bare(s))
  return first ? commandOf(first.split(/\s+/).filter((w) => w && !/^[<>]|^\d?>/.test(w))).kind : ''
}
// Each command of a line: its program, its arguments but the options, and its kind, each variable the line sets in its
// place. shfmt parses the line, so a command is found wherever the shell runs one, and nothing in what is only quoted: as
// zsh's, which an agent's shell may be, and which takes what bash does. It is a program started for each line, so the
// tally, which reads every command of every build, looks at a line's first command alone and starts none (shellKind).
// A line shfmt cannot parse is one the shell refuses, and ran nothing.
export const shellCommands = (command) => {
  const parsed = spawnSync(shfmt(), ['-ln=zsh', '--to-json'], { input: String(command || ''), encoding: 'utf8', maxBuffer: 1 << 28 })
  if (parsed.error) fault(`shfmt could not run: ${parsed.error.message}`)
  return parsed.status === 0 ? commandsIn(JSON.parse(parsed.stdout)) : []
}
// shfmt as PATH has it, else as the dev shell does, which who drives and the retro run outside of. That shell takes seconds to
// enter, so it is asked once where its own is.
let formatter = null
const shfmt = () => {
  if (formatter) return formatter
  if (!spawnSync('shfmt', ['--version']).error) return (formatter = 'shfmt')
  const asked = spawnSync('nix', ['develop', '--quiet', '--option', 'warn-dirty', 'false', top(), '-c', 'bash', '-c', 'command -v shfmt'], { encoding: 'utf8' })
  if (asked.status !== 0) fault(`shfmt is not on PATH, and the dev shell gave none: ${asked.error?.message || asked.stderr.trim().split('\n').at(-1) || `exit ${asked.status}`}`)
  return (formatter = asked.stdout.trim().split('\n').at(-1))
}
const commandsIn = (tree) => {
  const found = []
  const set = new Map()
  const textOf = (part) => {
    if (part.Parts) return part.Parts.map(textOf).join('')
    if (part.Type === 'ParamExp') return set.get(part.Param?.Value) ?? `$${part.Param?.Value}`
    return part.Value ?? '$()'
  }
  // A variable alone outside quotes may hold several words.
  const wordsOf = (word) => (word.Parts?.length === 1 && word.Parts[0].Type === 'ParamExp' ? textOf(word).split(/\s+/) : [textOf(word)])
  const visit = (node) => {
    if (!node || typeof node !== 'object') return
    // An assignment, or the loop's variable with its last word.
    const held = node.Type === 'WordIter' ? node.Items?.at(-1) : node.Value
    if (node.Name?.Value && held?.Parts) set.set(node.Name.Value, textOf(held))
    if (node.Type === 'CallExpr' && node.Args) {
      visit(node.Assigns)
      found.push(commandOf(node.Args.flatMap(wordsOf)))
      visit(node.Args)
    } else Object.values(node).forEach(visit)
  }
  visit(tree)
  return found
}
const commandOf = (all) => {
  let words = all
  while (words.length) {
    if (path.basename(words[0]) === 'rtk' && words[1] === 'read') return { program: words[0], rest: words.slice(2), kind: 'rtk read' }
    if (/^[A-Za-z_][A-Za-z0-9_]*=/.test(words[0]) || WRAPPERS.has(words[0])) words = words.slice(1)
    else if (words[0] === 'timeout') {
      words = words.slice(1)
      while (words[0]?.startsWith('-')) words = words.slice(1)
      words = words.slice(1)
    } else break
  }
  const name = path.basename(words[0] || '')
  const rest = words.slice(1).filter((w, i, args) => !w.startsWith('-') && !(name === 'git' && args[i - 1] === '-C'))
  return { program: words[0] || '', rest, kind: kindOf(name, rest, words.slice(1)) }
}
// A script given in the line, by an option before any argument (`args`), is no part of node's or python's kind.
const kindOf = (name, rest, args) => {
  if (WITH_SUB.has(name)) return rest[0] ? `${name} ${rest[0]}` : name
  if (name === 'node' || /^python3?$/.test(name)) {
    const inline = args.slice(0, args.indexOf(rest[0])).some((w) => /^-\w*[cep]$/.test(w))
    const script = rest[0] && !inline ? path.basename(rest[0]) : ''
    return [name, script, script === 'loop.mjs' ? rest[1] : null].filter(Boolean).join(' ')
  }
  return name
}
// The seconds a `sleep` command sleeps: the sum of its arguments, each a number with s, m, h or d (none: seconds), as
// sleep(1) takes them; 0 for a command whose kind is not sleep.
const SLEEP_UNITS = { '': 1, s: 1, m: 60, h: 3600, d: 86400 }
export const sleepSeconds = (command) => {
  if (shellKind(command) !== 'sleep') return 0
  const segment = String(command || '')
    .split(/&&|\|\||;|\||\n/)
    .map((x) => x.trim())
    .find((x) => /^sleep(\s|$)/.test(x))
  return (segment || '')
    .split(/\s+/)
    .slice(1)
    .reduce((sum, w) => {
      const m = /^(\d+(?:\.\d+)?)([smhd]?)$/.exec(w)
      return m ? sum + Number(m[1]) * SLEEP_UNITS[m[2]] : sum
    }, 0)
}
export const shellReads = (kind, command) => SHELL_READS.has(kind) && !(kind === 'sed' && /\s-i/.test(String(command)))
