// mapping.mjs: D-012's mapping, held once. Until 2026-12-19 the specs named the large unit a story (S1 to S16) and the
// slice one build delivers an epic (E01 to E67); the rename made the large unit an epic (EPn) and the slice a story
// (STnn), the numbers kept, under letters never used before, so every id written before it reads one way: an old
// `E12` is `ST12`, an old `S6` is `EP6`. History is never rewritten (commit messages, run records, shared reports,
// accepted proposals, decision records): every reader of an id or a trailer in the loop reads it through this module,
// and the rename script (scripts/d012-rename.mjs) takes its words from it, so none keeps a copy (AGENTS.md rule 4).

// The trailers a story's commits carry, by their name now, and the name each had before the rename.
export const TRAILERS = { story: 'Story', fixes: 'Fixes-story' }
const BEFORE = { [TRAILERS.story]: 'Epic', [TRAILERS.fixes]: 'Fixes-epic' }

// Where the specs are, now and before the rename, and how an epic's file is named: `epNN-<name>.md`, `sNN-<name>.md`
// before.
// Where the specs were before D-012; where they are now is the loop's config's `epics`, held there alone.
export const SPECS = { before: 'docs/design/stories' }
export const epicFile = (name) => name.replace(/^s(\d+)-/, 'ep$1-')

// A story's id in the new words: an old `Enn` is `STnn`; any other id (a new one, a change to the specs' `spec-…`) is
// itself.
export const storyId = (id) => {
  const m = String(id ?? '').match(/^E(\d+)$/)
  return m ? `ST${m[1]}` : id
}
// An epic's id in the new words: an old `Sn` is `EPn`.
export const epicId = (id) => {
  const m = String(id ?? '').match(/^S(\d+)$/)
  return m ? `EP${m[1]}` : id
}
// Every spelling a story's id has had, the new first: what a records folder, a section's heading, a shared report's
// name or a transcript's command may carry.
export const storyIds = (id) => {
  const now = storyId(id)
  const m = String(now ?? '').match(/^ST(\d+)$/)
  return m ? [now, `E${m[1]}`] : [now]
}

// A trailer's names, now and before the rename, for `git log --format=%(trailers:key=…)`: `story` or `fixes`.
export const trailerKeys = (kind) => [TRAILERS[kind], BEFORE[TRAILERS[kind]]]

// A trailer's values in a commit message, by its name now or before, each a story id in the new words.
const valuesOf = (message, name) => {
  const names = [name, BEFORE[name]].map((n) => n.replace(/[-]/g, '\\-'))
  const re = new RegExp(`^(?:${names.join('|')}):[ \\t]*(.+?)[ \\t]*$`, 'gm')
  return [...String(message || '').matchAll(re)].flatMap((m) => m[1].split(',').map((v) => storyId(v.trim())).filter(Boolean))
}
// The story a commit builds, by its last Story: trailer (Epic: before the rename); null with none.
export const storyIn = (message) => valuesOf(message, TRAILERS.story).pop() ?? null
// The stories whose landed code a commit fixes, by its Fixes-story: trailers (Fixes-epic: before the rename).
export const fixesIn = (message) => [...new Set(valuesOf(message, TRAILERS.fixes))]
// An extended regular expression for `git log -E --grep` that finds a story's commits by its trailer, in either words.
export const trailerGrep = (id) =>
  `^(${TRAILERS.story}|${BEFORE[TRAILERS.story]}):[[:space:]]*(${storyIds(id).map((x) => x.replace(/[.[\]()*+?^$\\|{}]/g, '\\$&')).join('|')})[[:space:]]*$`

// A run's records as the loop wrote them before the rename, read in the new words; a record written after it is itself.
// A brief held the epic it built as an object under `epic`, its story's id under `story` and its file under
// `story_path`; a report held the epic's id under `epic` and the story's under `story`.
export const briefRecord = (r) => {
  if (!r || typeof r !== 'object' || !r.epic || typeof r.epic !== 'object') return r
  const { epic, story, story_path: file, ...rest } = r
  return {
    ...rest,
    epic: epicId(story ?? null),
    epic_path: file ?? null,
    story: { ...epic, id: storyId(epic.id), depends_on: (epic.depends_on || []).map(storyId) },
    criteria: (r.criteria || []).map((c) => ({ ...c, text: idsIn(c.text) })),
  }
}
// A report: before the rename its `epic` named the story built (an E id, a change to the specs' id, or, in the oldest,
// the epic's whole object) and `story` the epic that held it; after it, `story` names the story and `epic` its EP id.
export const reportRecord = (r) => {
  if (!r || typeof r !== 'object') return r
  const old = r.epic !== undefined && r.epic !== null && !/^EP\d+$/.test(typeof r.epic === 'string' ? r.epic : '')
  if (!old) return r
  const { epic, story, ...rest } = r
  return { ...rest, story: storyId(typeof epic === 'object' ? epic.id : epic), epic: epicId(story ?? null) }
}
// An accepted proposal named its story under `epic`, an E id, before the rename.
export const proposalRecord = (p) => {
  if (!p || typeof p !== 'object' || !('epic' in p)) return p
  const { epic, ...rest } = p
  return { ...rest, story: storyId(epic) }
}

// The words of the rename, for the rename script: each word of the two units swapped for the other in every case (a
// word inside another, `history`, left alone), an article that no longer fits mended, and every id and path.
const WORDS = {
  story: 'epic', Story: 'Epic', STORY: 'EPIC', stories: 'epics', Stories: 'Epics', STORIES: 'EPICS',
  epic: 'story', Epic: 'Story', EPIC: 'STORY', epics: 'stories', Epics: 'Stories', EPICS: 'STORIES',
}
export const renameWords = (text) =>
  text
    .replace(/(?<![Hh]i)(STORIES|Stories|stories|STORY|Story|story|EPICS|Epics|epics|EPIC|Epic|epic)/g, (w) => WORDS[w])
    .replace(/\b([aA]) (epics?|Epics?)\b/g, '$1n $2')
    .replace(/\b([aA])n (stor(?:y|ies)|Stor(?:y|ies))\b/g, '$1 $2')
// Ids: `Enn` and `Sn` (and the templates' `E<nn>` and `S<n>`) in the new letters.
export const idsIn = (text) =>
  String(text ?? '')
    .replace(/\bE(\d+|<nn?>)(?![\w-])/g, 'ST$1')
    .replace(/\bS(\d+|<nn?>)(?![\w-])/g, 'EP$1')
// Paths: the specs' folder, moved to `epics` (the config's), and an epic's file.
export const pathsIn = (text, epics) =>
  text.replaceAll(`${SPECS.before}`, epics).replace(/\bs(\d+|<n>)-([a-z0-9<>-]+\.md)\b/g, 'ep$1-$2')
