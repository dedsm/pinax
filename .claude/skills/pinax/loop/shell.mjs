// shell.mjs: what a shell command an agent ran is: the programs it runs, each with its kind, whether it only reads, and how
// long it slept, as the tally and the driver's figures (driver.mjs) read a transcript.
import path from 'node:path'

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
export const shellKind = (command) => shellCommands(command)[0]?.kind || ''
// Each command of a line, but a `cd` and what only sets variables: its program as written, its arguments but the options,
// and its kind.
export const shellCommands = (command) => {
  const segments = String(command || '')
    .replace(/\\\n/g, ' ')
    .split(/&&|\|\||;|\||\n/)
    .map((s) => s.trim())
    .filter((s) => s && !s.startsWith('#'))
  const bare = (s) => /^cd(\s|$)/.test(s) || s.split(/\s+/).every((w) => /^[A-Za-z_][A-Za-z0-9_]*=/.test(w))
  return segments.filter((s) => !bare(s)).map(commandOf)
}
const commandOf = (segment) => {
  let words = segment.split(/\s+/).filter((w) => w && !/^[<>]|^\d?>/.test(w))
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
  const rest = words.slice(1).filter((w, i, all) => !w.startsWith('-') && !(name === 'git' && all[i - 1] === '-C'))
  return { program: words[0] || '', rest, kind: kindOf(name, rest) }
}
const kindOf = (name, rest) => {
  if (WITH_SUB.has(name)) return rest[0] ? `${name} ${rest[0]}` : name
  if (name === 'node' || /^python3?$/.test(name)) {
    const script = rest[0] ? path.basename(rest[0]) : ''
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
