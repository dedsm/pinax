// The project's side of the workflows' offline tests (`node .claude/skills/pinax/workflows/test/run.mjs [scenario…]`):
// everything run.mjs knows about Pinax lives here, so the harness itself stays generic (Proofhouse can take run.mjs
// back with a config of its own). run.mjs never names a Pinax command, path, size or role but through this object.

import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

// The fake dev script the throwaway checkout holds in place of the project's (fake-dev.sh, beside this file): it
// answers each command from a mode the scenario sets in .git/fake/<command> (test: red, compile or pass; check: pass,
// fail, huge, slow or hang-once), so no real build runs.
const FAKE_DEV = fs.readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake-dev.sh'), 'utf8')

export default {
  name: 'pinax',
  // The workflows, by their path in the checkout; run.mjs copies this directory (its test/ aside) into each throwaway
  // checkout, so run.sh, watch.sh and bin/ run for real.
  workflowDir: '.claude/skills/pinax/workflows',
  scripts: { feat: 'feat.js', review: 'review.js', retro: 'retro.js' },
  // The throwaway checkout's files: the fake dev script, a code file, the test files, and what git ignores.
  files: {
    'scripts/dev': { mode: 0o755, text: FAKE_DEV },
    'src/lib.rs': { text: 'pub fn answer() -> u32 {\n    0\n}\n' },
    'tests/tests/a.rs': { text: '#[test]\nfn it() {}\n' },
    'tests/tests/b.rs': { text: '#[test]\nfn it() {}\n' },
    '.gitignore': { text: '/tmp/\n/target/\n' },
    'docs/story.md': { text: '# Story\n' },
  },
  code: 'src/lib.rs',
  tests: ['tests/tests/a.rs', 'tests/tests/b.rs'],
  // A brace list as a test author might write it, and the plain paths it stands for.
  braced: { written: 'tests/tests/{a,b}.rs', paths: ['tests/tests/a.rs', 'tests/tests/b.rs'] },
  test: (paths) => `scripts/dev test ${paths.join(' ')}`,
  check: 'scripts/dev check',
  // Done check commands the COMMAND form must accept, beyond test and check.
  extraChecks: ['scripts/dev check --nix'],
  // A command the COMMAND form refuses, which goes back to the test author once.
  oddTest: 'scripts/dev test tests/tests/{a,b}.rs',
  // Where the feat skill keeps each run's directory and its result.json, which the retro reads.
  runDir: (epic) => `tmp/pinax/feat-${epic}-test`,
  // A review's own run directory, when review runs alone.
  reviewDir: (name) => `tmp/pinax/review-${name}`,
  // The size rules the triage is given, word for word (docs/design/stories/index.md#epic-sizes).
  sizeRule:
    "XS: one behaviour, up to 3 files, in one context's crates. S: up to 10 files, about 400 changed lines of code and tests, in one context's crates. M: up to 25 files, about 1,200 lines, and at most two contexts' crates. Bigger than M otherwise. The kernel types they add, the adapters implementing their ports, the composition root's wiring of their verbs (crates/pinax-cli) and the harness do not count as more.",
  // Review's lenses by size, and those any risk trigger adds.
  lenses: { XS: ['correctness'], S: ['correctness', 'docs'], M: ['correctness', 'docs', 'architecture'] },
  riskLenses: ['security'],
  // One trigger from feat's fixed list.
  trigger: 'the build workflows themselves',
  // The model and the effort of every role (decided with Proofhouse, 2026-12-12).
  roles: {
    feat: {
      triage: { model: 'opus', effort: 'high' },
      author: { model: 'opus', effort: 'high' },
      arbiter: { model: 'opus', effort: 'high' },
      causes: { model: 'sonnet', effort: 'medium' },
      runner: { model: 'sonnet', effort: 'low' },
    },
    risks: { low: { model: 'opus', effort: 'medium' }, medium: { model: 'opus', effort: 'high' }, high: { model: 'opus', effort: 'xhigh' } },
    review: {
      lenses: {
        correctness: { model: 'opus', effort: 'high' },
        docs: { model: 'sonnet', effort: 'medium' },
        architecture: { model: 'opus', effort: 'high' },
        security: { model: 'opus', effort: 'high' },
      },
      verifier: { model: 'opus', effort: 'high' },
      runner: { model: 'sonnet', effort: 'low' },
    },
    retro: {
      list: { model: 'sonnet', effort: 'low' },
      reader: { model: 'sonnet', effort: 'low' },
      state: { model: 'sonnet', effort: 'low' },
      guardrails: { model: 'opus', effort: 'high' },
    },
  },
  // The role an agent call plays, by its script and label (a relay is any call whose prompt starts run.sh), so every
  // call's model and effort can be checked against roles.
  roleOf(script, label, relay, risk) {
    const r = this.roles
    if (script === 'feat') {
      if (relay) return r.feat.runner
      if (label === 'triage') return r.feat.triage
      if (/^(test-author|narrow)-/.test(label)) return r.feat.author
      if (/^arbiter-/.test(label)) return r.feat.arbiter
      if (/^(build|fix)-/.test(label)) return r.risks[risk]
      if (label === 'causes') return r.feat.causes
    }
    if (script === 'review') {
      if (relay) return r.review.runner
      if (/^lens:/.test(label)) return r.review.lenses[label.slice(5)]
      if (label === 'verify') return r.review.verifier
    }
    if (script === 'retro') {
      if (label === 'list') return r.retro.list
      if (/^read:/.test(label)) return r.retro.reader
      if (/^state-/.test(label)) return r.retro.state
      if (label === 'guardrails') return r.retro.guardrails
    }
    return null
  },
}
