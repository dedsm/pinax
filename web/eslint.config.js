import { readdirSync, readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { join } from 'node:path'
import primer from 'eslint-plugin-primer-react'
import hooks from 'eslint-plugin-react-hooks'
import tseslint from 'typescript-eslint'

const require = createRequire(import.meta.url)

// The decision records of the tree being read, by number: ESLint runs in its web/ (scripts/check.d/web).
const RECORDS = join(process.cwd(), '../docs/design/decisions')
const recordOf = (number) => {
  const file = readdirSync(RECORDS).find((name) => name.startsWith(`${number.toLowerCase()}-`))
  return file ? readFileSync(join(RECORDS, file), 'utf8') : ''
}

// Primer says itself which of its components are deprecated.
const { components } = require('@primer/react/generated/components.json')
const deprecated = Object.values(components)
  .filter(({ status, importPath }) => status === 'deprecated' && importPath === '@primer/react')
  .map(({ name }) => name)

const DEPRECATED = [
  {
    regex: '^@primer/react/(deprecated|test-helpers)',
    message: 'A deprecated component: use the one that replaced it.',
  },
  { regex: '^@primer/react/lib', message: 'Primer is imported by its public names.' },
  {
    regex: '^@primer/react$',
    importNames: deprecated,
    message: 'A deprecated component: use the one that replaced it.',
  },
]
const OUTSIDE_UI = {
  regex: '^(@primer|styled-components|@github)/',
  message: 'The design system is imported in web/src/ui/ alone, which passes its components on.',
}

const SHORTCUTS = 'src/shared/shortcuts.ts'
const OUTSIDE_SHORTCUTS = {
  regex: '^tinykeys(/|$)',
  message: `The key a person presses is used in web/${SHORTCUTS} alone.`,
}

// Each reached in one file of the app (D-043, D-075, D-102); the keys, in the one that declares each shortcut (D-074).
const REACHES = {
  'src/clock.ts': {
    what: 'The clock',
    globals: ['Date', 'performance', 'Temporal', 'setTimeout', 'setInterval'],
    properties: [],
  },
  'src/storage.ts': {
    what: 'Storage',
    globals: ['localStorage', 'sessionStorage', 'indexedDB', 'caches', 'cookieStore'],
    properties: [['document', 'cookie']],
  },
  'src/network.ts': {
    what: 'The network',
    globals: ['fetch', 'XMLHttpRequest', 'WebSocket', 'WebSocketStream', 'WebTransport', 'EventSource'],
    properties: [['navigator', 'sendBeacon']],
  },
  'src/history.ts': {
    what: 'The page’s address, with its history,',
    globals: ['location', 'history', 'navigation'],
    properties: ['location', 'URL', 'documentURI'].map((name) => ['document', name]),
  },
  'src/desktop.ts': { what: 'What the app lends its page', globals: ['pinaxApp'], properties: [] },
  [SHORTCUTS]: {
    what: 'The key a person presses',
    globals: [],
    properties: ['key', 'code', 'keyCode', 'charCode', 'which'].map((name) => [undefined, name]),
  },
}
const GLOBAL_OBJECTS = ['window', 'globalThis', 'self', 'top', 'parent', 'frames']

const reached = (file) => {
  const banned = Object.entries(REACHES).filter(([place]) => place !== file)
  const message = (place, what) => `${what} is used in web/${place} alone.`
  return {
    'no-restricted-globals': [
      'error',
      ...banned.flatMap(([place, { what, globals }]) =>
        globals.map((name) => ({ name, message: message(place, what) })),
      ),
    ],
    'no-restricted-properties': [
      'error',
      ...banned.flatMap(([place, { what, globals, properties }]) =>
        [...GLOBAL_OBJECTS.flatMap((object) => globals.map((name) => [object, name])), ...properties].map(
          ([object, property]) => ({ object, property, message: message(place, what) }),
        ),
      ),
    ],
  }
}

const CONTROLS =
  'a|area|audio|button|datalist|details|dialog|embed|fieldset|form|iframe|input|label|legend|menu|meter|object|optgroup|option|output|progress|select|summary|textarea|video'

const EXPERIMENTAL = /^@primer\/react\/(experimental|next)$/

const app = {
  rules: {
    // Our own code: D-031, "web app lint rules".
    recorded: {
      create: ({ sourceCode, report }) => {
        const judged = (node) => {
          if (!EXPERIMENTAL.test(node.source?.value)) return
          const above = sourceCode.getCommentsBefore(node).at(-1)
          const cited = above?.loc.end.line === node.loc.start.line - 1 && /^ (D-\d{3})$/.exec(above.value)
          const record = cited ? recordOf(cited[1]) : ''
          const names = (node.specifiers ?? []).map(
            ({ imported, local }) => (node.type.startsWith('Import') ? imported : local)?.name,
          )
          for (const name of names.length ? names : [undefined]) {
            if (!name || !new RegExp(`\\b${name}\\b`).test(record)) {
              report({
                node,
                message: `${name ?? 'All of it'} is experimental: cite the decision record that names it above.`,
              })
            }
          }
        }
        return { ImportDeclaration: judged, ExportNamedDeclaration: judged, ExportAllDeclaration: judged }
      },
    },
    // Our own code: D-031, "web app lint rules".
    comment: {
      create: ({ sourceCode, report }) => ({
        Program() {
          for (const comment of sourceCode.getAllComments()) {
            const alone = sourceCode.lines[comment.loc.start.line - 1].trim() === `//${comment.value}`
            if (comment.type !== 'Line' || !alone || !/^ D-\d{3}$/.test(comment.value)) {
              report({ loc: comment.loc, message: "No comment but a line that is only a decision record's number." })
            }
          }
        },
      }),
    },
  },
}

const files = ['src/**/*.{js,jsx,mjs,cjs,ts,tsx,mts,cts}']

const SYNTAX = [
  {
    selector: `JSXOpeningElement[name.name=/^(${CONTROLS})$/]`,
    message: 'A plain control: use the design system’s, from web/src/ui/.',
  },
  {
    selector:
      'JSXOpeningElement[name.name=/^[a-z]/] > JSXAttribute[name.name=/^(role|tabIndex|contentEditable|on[A-Z].*)$/]',
    message: 'A plain control made of another element: use the design system’s, from web/src/ui/.',
  },
  {
    selector: 'JSXAttribute[name.name=/^(style|sx)$/]',
    message: 'An inline style: use a component’s own properties, or a CSS module with the design system’s tokens.',
  },
  {
    selector: 'JSXAttribute[name.name="aria-keyshortcuts"]:not([value.expression.callee.name="toldOf"])',
    message: 'A shortcut is told as web/src/shared/shortcuts.ts declares it.',
  },
  {
    selector: 'JSXAttribute[name.name="dangerouslySetInnerHTML"]',
    message: 'A store’s text is never markup (D-043).',
  },
  {
    selector: 'ImportExpression',
    message: 'An import is written at the top of the file, where the lint reads it.',
  },
]

const PICKER = 'src/file.ts'

// The browser's own window for a file, asked for in one file of the app (D-103).
const ASKS_FOR_A_FILE = [
  'CallExpression[callee.property.name="createElement"][arguments.0.value="input"]',
  'JSXAttribute[name.name="type"][value.value="file"]',
].map((selector) => ({ selector, message: `A file is asked for in web/${PICKER} alone.` }))

export default [
  { ignores: ['src/generated.ts'] },
  {
    files,
    // A promise is told by its type, so the types of the tree being read are built, by its own tsconfig.json.
    languageOptions: {
      parser: tseslint.parser,
      parserOptions: { ecmaFeatures: { jsx: true }, projectService: true, tsconfigRootDir: process.cwd() },
    },
    linterOptions: { noInlineConfig: true },
    plugins: { 'primer-react': primer, 'react-hooks': hooks, '@typescript-eslint': tseslint.plugin, app },
    settings: primer.configs.recommended.settings,
    rules: {
      ...Object.fromEntries(Object.keys(primer.rules).map((rule) => [`primer-react/${rule}`, 'error'])),
      ...reached(null),
      // Of React's lint its two rules alone: the others are for React's compiler, which the app does not use (D-086).
      'react-hooks/rules-of-hooks': 'error',
      'react-hooks/exhaustive-deps': 'error',
      '@typescript-eslint/no-floating-promises': 'error',
      'app/comment': 'error',
      'app/recorded': 'error',
      'no-restricted-imports': ['error', { patterns: [...DEPRECATED, OUTSIDE_UI, OUTSIDE_SHORTCUTS] }],
      'no-restricted-syntax': ['error', ...SYNTAX, ...ASKS_FOR_A_FILE],
    },
  },
  {
    files: files.map((glob) => glob.replace('src/', 'src/ui/')),
    rules: { 'no-restricted-imports': ['error', { patterns: [...DEPRECATED, OUTSIDE_SHORTCUTS] }] },
  },
  {
    files: [SHORTCUTS],
    rules: { 'no-restricted-imports': ['error', { patterns: [...DEPRECATED, OUTSIDE_UI] }] },
  },
  { files: [PICKER], rules: { 'no-restricted-syntax': ['error', ...SYNTAX] } },
  ...Object.keys(REACHES).map((file) => ({ files: [file], rules: reached(file) })),
]
