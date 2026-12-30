#!/usr/bin/env node
// Whether the macOS package's workflow asks for a Mac (mac-package.yml): it does unless the binary cache says it holds
// the store path Nix gives this tree's Mac package. Nix works the path out on any platform, so the question is asked on
// Linux, and no list of the files that change the package is kept. The path is the package's before it is given its date
// (nix/package.nix), which each commit moves and no Mac is needed for.
//   node scripts/mac-wanted.mjs <cache URL> [<seconds to wait for the cache>]
// It writes wanted=true or wanted=false to GitHub's step outputs (GITHUB_OUTPUT), and fails, writing neither, when Nix
// gives no path.
import { execFileSync } from 'node:child_process'
import { appendFileSync } from 'node:fs'

const [cache, seconds = '20'] = process.argv.slice(2)

const nix = () => {
  try {
    return execFileSync('nix', ['eval', '--raw', '.#packages.aarch64-darwin.default.undated.outPath'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] })
  } catch (failed) {
    console.error(`Nix gives no path for the Mac package: ${failed.status === null ? failed.message : `nix eval exited ${failed.status}`}`)
    process.exit(1)
  }
}
const path = nix()
const hash = path.match(/^\/nix\/store\/([0-9a-z]{32})-/)?.[1]
if (!hash) {
  console.error(`Nix gives no path for the Mac package: it printed '${path}'`)
  process.exit(1)
}

// The status the cache answers with for the path's description, or why it answered none.
const answer = async () => {
  try {
    const response = await fetch(`${cache}/${hash}.narinfo`, { signal: AbortSignal.timeout(Number(seconds) * 1000) })
    await response.body?.cancel()
    return response.status
  } catch (failed) {
    return failed.cause?.code || failed.name
  }
}
const said = await answer()
const held = said === 200
appendFileSync(process.env.GITHUB_OUTPUT, `wanted=${!held}\n`)
console.log(
  held
    ? `the cache holds ${path}: no Mac is asked for`
    : said === 404
      ? `the cache lacks ${path}: a Mac is asked for`
      : `no clear answer from the cache (${said}) about ${path}: a Mac is asked for`,
)
