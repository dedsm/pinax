// The features of the app (web/src/features/), in rows: one uses only those in a row under its own (D-075). This is the
// one list of them; a new feature is named here, and moving one to another row is a decision record.
const ROWS = [
  ['day', 'changed'],
  ['page'],
  ['meetings', 'reviews', 'lists', 'inbox'],
  ['tasks'],
  ['work', 'computer'],
  ['sessions', 'find', 'privacy', 'start', 'reports'],
]

const FEATURES = '^src/features/'
const OFFER = `${FEATURES}[^/]+/index\\.ts$`
const any = (names) => `(?:${names.join('|')})`

const rows = ROWS.flatMap((row, at) =>
  row.map((name) => ({
    name: `rows: ${name} uses only the features in a row under its own`,
    severity: 'error',
    from: { path: `${FEATURES}${name}/` },
    to: { path: FEATURES, pathNot: `${FEATURES}${any([name, ...ROWS.slice(at + 1).flat()])}/` },
  })),
)

export default {
  forbidden: [
    ...rows,
    {
      name: 'offers: a feature is used by what its index.ts offers',
      severity: 'error',
      from: { path: `${FEATURES}([^/]+)/` },
      to: { path: FEATURES, pathNot: [`${FEATURES}$1/`, OFFER] },
    },
    {
      name: 'offers: app.tsx uses a feature by what its index.ts offers',
      severity: 'error',
      from: { path: '^src/app\\.tsx$' },
      to: { path: FEATURES, pathNot: OFFER },
    },
    {
      name: 'root: app.tsx alone, outside the features, uses one',
      severity: 'error',
      from: { path: '^src/', pathNot: `${FEATURES}|^src/app\\.tsx$` },
      to: { path: FEATURES },
    },
    {
      name: 'named: every feature has its row',
      severity: 'error',
      from: {},
      to: { path: FEATURES, pathNot: `${FEATURES}${any(ROWS.flat())}/` },
    },
    {
      name: 'circles: no files import each other in a circle',
      severity: 'error',
      from: { pathNot: '^src/shared/text/' },
      to: { circular: true },
    },
  ],
  options: { tsPreCompilationDeps: true, doNotFollow: { path: 'node_modules' } },
}
