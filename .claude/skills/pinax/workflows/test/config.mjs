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

// The project's specifics, which the workflows load too: config.js beside them, evaluated as the Workflow runtime would
// run it (its body returns them).
const projectFile = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'config.js')
export const loadProject = (file) => new Function(fs.readFileSync(file, 'utf8').replace(/^export const meta = /m, 'const meta = '))()
const project = loadProject(projectFile)
const many = (n) => Array.from({ length: n }, (_, i) => `tests/tests/t${String(i + 1).padStart(2, '0')}.rs`)

// What a scenario's helpers need from a project: its dev command's test and check, where a run's directory goes, the
// fake checkout's files (the dev stand-in at the project's dev path).
const forProject = (p) => ({
  project: p,
  test: (paths) => `${p.dev} test ${paths.join(' ')}`,
  check: p.check,
  runDir: (epic) => `${p.reports}/feat-${epic}-test`,
  reviewDir: (name) => `${p.reports}/review-${name}`,
  files: {
    [p.dev]: { mode: 0o755, text: FAKE_DEV },
    'src/lib.rs': { text: 'pub fn answer() -> u32 {\n    0\n}\n' },
    'tests/tests/a.rs': { text: '#[test]\nfn it() {}\n' },
    'tests/tests/b.rs': { text: '#[test]\nfn it() {}\n' },
    // git ignores tmp/ and target/ only: a project's own ignored paths (config.js's ignore) the loop leaves out itself.
    '.gitignore': { text: '/tmp/\n/target/\n' },
    'docs/story.md': { text: '# Story\n' },
  },
})
// Another project, to show the loop's core is the project's to configure: its dev command elsewhere (tools/dev), a
// pytest-like red rule (fake-dev.sh prints pytest's summary under FAKE_STYLE=pytest), its run directories, scratch and
// ignored paths under build/ (no tmp/, and build/ not in .gitignore: the loop leaves it out itself), its own measure rules and decision records, a CPU source of its own (the work
// counter fake-dev.sh's ticking mode moves, as a container's CPU would) and a teardown after a stopped run.
const swap = (v) => (typeof v === 'string' ? v.split('scripts/dev').join('tools/dev') : v)
const altProject = {
  ...Object.fromEntries(Object.entries(project).map(([k, v]) => [k, swap(v)])),
  red: { red: '^=+ [0-9]+ failed', notRed: 'ERROR collecting' },
  reports: 'build/out/loop',
  scratch: 'build/scratch',
  ignore: ['build'],
  measureRules: { tests: '^tests/tests/', skip: '^src/' },
  cpu: 'tail -n 1 .git/fake/ticks 2>/dev/null || echo 0',
  onStop: 'echo "stopped $1" >>.git/fake/on-stop.log',
  decisions: 'adr',
}

export default {
  name: 'pinax',
  project,
  ...forProject(project),
  forProject,
  altProject,
  // The workflows, by their path in the checkout; run.mjs copies this directory (its test/ aside) into each throwaway
  // checkout, so run.sh, watch.sh and bin/ run for real.
  workflowDir: '.claude/skills/pinax/workflows',
  scripts: { feat: 'feat.js', review: 'review.js', retro: 'retro.js' },
  code: 'src/lib.rs',
  // What the code and the tests hold: the code as built (the tests pass), another change, a test red against the
  // code before the build, one that passes, one that does not compile.
  builtCode: 'pub fn answer() -> u32 {\n    42\n}\n',
  otherCode: 'pub fn answer() -> u32 {\n    7\n}\n',
  redTest: '#[test]\nfn it() { assert_eq!(answer(), 42); }\n',
  passingTest: '#[test]\nfn it() { assert_eq!(1, 1); }\n',
  brokenTest: '#[test]\nfn it() { compile_error!("x"); }\n',
  tests: ['tests/tests/a.rs', 'tests/tests/b.rs'],
  missingTest: 'tests/tests/nope.rs',
  many,
  // A brace list as a test author might write it, and the plain paths it stands for.
  braced: { written: 'tests/tests/{a,b}.rs', paths: ['tests/tests/a.rs', 'tests/tests/b.rs'] },
  // Done check commands the project's forms accept, beyond test and check.
  extraChecks: [`${project.check} --nix`],
  // A command the forms refuse, which goes back to the test author once.
  oddTest: `${project.dev} test tests/tests/{a,b}.rs`,
  // Argument lists for the dev command, each run through the real one (which refuses with exit 2 before it builds
  // anything) and the stand-in: both must refuse the same ones.
  devArgs: ['', 'bogus', 'test', 'check --bogus', 'check --nix --nix', 'check extra', 'check', 'check --nix', 'test tests/tests/a.rs'],
  // Outputs the red rule must call red or not, as run.sh applies it.
  redCases: [
    { command: "printf 'test result: FAILED. 0 passed; 1 failed; 0 ignored\\n'; exit 101", red: true },
    { command: "printf 'ok    a\\nFAIL  b\\n\\n1 of 2 scenarios passed\\n'; exit 1", red: true },
    { command: "printf '2 of 2 scenarios passed\\n'", red: false },
    { command: "printf 'error[E0425]: x\\nerror: could not compile a\\n'; exit 101", red: false },
    { command: "printf 'scripts/dev: no test file tests/tests/x.rs\\n'; exit 1", red: false },
    { command: "printf 'SyntaxError: Unexpected token\\n'; exit 1", red: false },
    { command: "printf 'error[E0425]: x\\ntest result: FAILED. 0 passed; 1 failed\\n'; exit 101", red: false },
  ],
  altEnv: { FAKE_STYLE: 'pytest' },
  sizeRule: project.sizeRule,
  // Review's lenses by size, and those any risk trigger adds.
  lenses: { XS: ['correctness'], S: ['correctness', 'docs'], M: ['correctness', 'docs', 'architecture'] },
  riskLenses: ['security'],
  // One trigger from the project's list.
  trigger: project.triggers.find((t) => /workflows/.test(t)) || project.triggers[0],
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
