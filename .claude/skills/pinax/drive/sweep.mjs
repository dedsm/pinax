// node drive/sweep.mjs <target>...: in each cargo target's debug/deps, among test and build executables sharing a
// stem (the name before its last '-'), keeps the newest and deletes older copies untouched for 2 hours. Libraries
// (any name with a dot) are never touched. A lane's deps grow by a full set of test binaries every few builds.
import fs from 'node:fs'
import path from 'node:path'
const old = Date.now() - 2 * 3600 * 1000
for (const target of process.argv.slice(2)) {
  const deps = path.join(target, 'debug', 'deps')
  if (!fs.existsSync(deps)) continue
  let before = 0, freed = 0
  const byStem = new Map()
  for (const name of fs.readdirSync(deps)) {
    const file = path.join(deps, name)
    const st = fs.statSync(file)
    before += st.size
    if (!st.isFile() || name.includes('.') || !(st.mode & 0o100)) continue
    const stem = name.replace(/-[0-9a-f]+$/, '')
    byStem.set(stem, [...(byStem.get(stem) || []), { file, mtime: st.mtimeMs, size: st.size }])
  }
  for (const copies of byStem.values()) {
    copies.sort((a, b) => b.mtime - a.mtime)
    for (const c of copies.slice(1)) if (c.mtime < old) { fs.rmSync(c.file); freed += c.size }
  }
  const gb = n => (n / 2 ** 30).toFixed(1)
  console.log(`${deps}: ${gb(before)} GB, ${gb(freed)} GB freed`)
}
