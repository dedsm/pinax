// A GitHub workflow of the checkout read as text, for the tests that hold one to what it must do: its jobs, their steps
// and their scripts.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { CHECKOUT } from './harness.mjs'

export const code = (text) => text.split('\n').filter((l) => !/^\s*#/.test(l)).join('\n')

export const workflowText = (file) => fs.readFileSync(path.join(CHECKOUT, '.github/workflows', file), 'utf8')

// A job's lines, from its key under `jobs:` to the next one's.
export const jobsOf = (text) => {
  const body = text.slice(text.indexOf('\njobs:\n') + '\njobs:\n'.length)
  return Object.fromEntries(body.split(/^(?=  [\w-]+:$)/m).filter((b) => /^  [\w-]+:\n/.test(b)).map((b) => [b.slice(2, b.indexOf(':')), b]))
}

const listed = (job) => job.slice(job.indexOf('\n    steps:\n') + '\n    steps:\n'.length).split(/^(?=      - )/m).filter((s) => s.startsWith('      - '))

// A job's steps, each its lines; an alias (`- *name`) stands for the step of the workflow anchored `&name`.
export const stepsOf = (text, job) => {
  const anchored = Object.values(jobsOf(code(text))).filter((b) => b.includes('\n    steps:\n')).flatMap(listed)
  return listed(code(job)).map((s) => {
    const alias = s.match(/^      - \*([\w-]+)\s*$/m)
    return alias ? anchored.find((a) => a.startsWith(`      - &${alias[1]}\n`)) : s
  })
}

// A step's script, its `run: |` block.
export const scriptOf = (step) => {
  const at = step.indexOf('        run: |\n')
  assert.ok(at >= 0, `the step has a script: ${step}`)
  return step.slice(at + '        run: |\n'.length).split('\n').map((l) => l.slice(10)).join('\n')
}

// The shares a job's matrix declares, `<i>/<n>` each.
export const sharesOf = (job) => {
  const [, said] = code(job).match(/^        share: \[([^\]\n]*)\]$/m) || []
  assert.ok(said, 'the job declares its shares')
  return said.split(',').map((s) => s.trim())
}
