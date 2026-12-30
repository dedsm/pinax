import { type KeybindingPress, matchKeybindingPress, parseKeybinding } from 'tinykeys'

export interface Shortcut {
  keys: readonly [string, ...string[]]
  orCmd?: true
  does: string
  where: string
  evenWhileComposing?: true
}

const WITH_ANY = '[Shift]+[Alt]+[Control]+[Meta]'

const WHILE_TYPING = "while you type in a box or use a session's screen"

const ANYWHERE = {
  find: {
    keys: ['[Shift]+/', 'Control+k'],
    orCmd: true,
    does: 'Find a page',
    where: `On every screen, but not ${WHILE_TYPING}, nor in a meeting shown alone`,
  },
  capture: {
    keys: ['n'],
    does: 'Capture something',
    where: `On every screen, but not ${WHILE_TYPING}, nor with a box or a menu open, nor in a meeting shown alone`,
  },
  undo: {
    keys: ['Control+z'],
    orCmd: true,
    does: 'Undo the last change, while its line or its Undo is shown',
    where: `On every screen, but not ${WHILE_TYPING}`,
  },
  hide: {
    keys: ['Control+Shift+h'],
    does: 'Hide what is private, or show everything again',
    where: "On every screen, while you type and in a session's screen too",
  },
} satisfies Record<string, Shortcut>

const IN_ONE_PLACE = {
  keep: {
    keys: ['[Shift]+[Alt]+Control+Enter'],
    orCmd: true,
    does: 'Keep what is written',
    where: 'In a box of several lines',
  },
  keepTheLine: {
    keys: [`${WITH_ANY}+Enter`],
    does: 'Keep what is written',
    where: 'In a box of one line that is saved, or one with a date',
  },
  next: {
    keys: [`${WITH_ANY}+ArrowDown`],
    does: 'Choose the next page',
    where: 'In Find a page',
  },
  previous: {
    keys: [`${WITH_ANY}+ArrowUp`],
    does: 'Choose the page before',
    where: 'In Find a page',
  },
  open: {
    keys: [`${WITH_ANY}+Enter`],
    does: 'Open the page that is chosen',
    where: 'In Find a page',
  },
  finish: {
    keys: [`${WITH_ANY}+Enter`, `${WITH_ANY}+Space`],
    does: 'Finish the task, once however long the key is held',
    where: 'On the button that finishes a task',
  },
  leave: {
    keys: ['Control+Shift+l'],
    does: "Leave the session's screen, which goes on running",
    where: "In a session's screen",
    evenWhileComposing: true,
  },
  newLine: {
    keys: ['Shift+Enter'],
    does: 'Begin a new line, and send nothing yet',
    where: "In a session's screen",
  },
  copy: {
    keys: ['Control+Shift+c'],
    does: 'Copy what is selected',
    where: "In a session's screen",
    evenWhileComposing: true,
  },
  controlN: {
    keys: ['Control+Shift+n'],
    does: 'Send the program Ctrl+N',
    where: "In a session's screen in the Pinax app, since a browser keeps it",
  },
} satisfies Record<string, Shortcut>

export const PARTS: Record<string, Record<string, Shortcut>> = { Anywhere: ANYWHERE, 'In one place': IN_ONE_PLACE }

const SHORTCUTS: Record<keyof typeof ANYWHERE | keyof typeof IN_ONE_PLACE, Shortcut> = { ...ANYWHERE, ...IN_ONE_PLACE }

type Name = keyof typeof SHORTCUTS

const withCmd = ({ keys, orCmd }: Shortcut) =>
  keys.flatMap((key) => (orCmd && key.includes('Control') ? [key, key.replace('Control', 'Meta')] : [key]))

const PRESSES = new Map(
  Object.entries(SHORTCUTS).map(([name, shortcut]) => [name, withCmd(shortcut).flatMap(parseKeybinding)]),
)

// D-031
function isOnAnotherAlphabet(event: KeyboardEvent, [held, optional, key]: KeybindingPress) {
  if (!held.includes('Shift') || /^[a-z]$/i.test(event.key)) return false
  return matchKeybindingPress(event, [held, optional, `Key${String(key).toUpperCase()}`])
}

export function isPressed(name: Name, event: KeyboardEvent) {
  if (event.isComposing && !SHORTCUTS[name].evenWhileComposing) return false
  const presses = PRESSES.get(name) ?? []
  return presses.some((press) => matchKeybindingPress(event, press) || isOnAnotherAlphabet(event, press))
}

const LEFT_TO_THE_BROWSER = [
  'Control+Shift+v',
  'Shift+Insert',
  'Paste',
  'Control+Insert',
  '[Shift]+Control++',
  '[Shift]+Control+=',
  '[Shift]+Control+-',
  '[Shift]+Control+0',
  'Control+Digit0',
].flatMap(parseKeybinding)

const MAKES_A_LETTER = ['Dead', 'Process', 'Compose', 'AltGraph', 'Unidentified']

const IS_MAC = navigator.platform.startsWith('Mac')

function isALetter({ key, altKey, ctrlKey, isComposing, keyCode }: KeyboardEvent) {
  if (isComposing || keyCode === 229 || MAKES_A_LETTER.includes(key)) return true
  if ([...key].length !== 1) return false
  return !ctrlKey && (IS_MAC || !altKey)
}

export const isLeftToTheBrowser = (event: KeyboardEvent) =>
  event.metaKey ||
  isALetter(event) ||
  LEFT_TO_THE_BROWSER.some((press) => matchKeybindingPress(event, press) || isOnAnotherAlphabet(event, press))

const SIGNS: Record<string, string> = { Control: 'Ctrl', Meta: 'Cmd', ArrowDown: 'Down arrow', ArrowUp: 'Up arrow' }

function signOf(binding: string) {
  const [[held, , key] = [[], [], '']] = parseKeybinding(binding)
  const letter = held.length > 0 && String(key).length === 1 ? String(key).toUpperCase() : String(key)
  return [...held, letter].map((part) => SIGNS[part] ?? part).join('+')
}

export const signsOf = (shortcut: Shortcut) => withCmd(shortcut).map(signOf)

export const signFor = (name: Name) => signOf(SHORTCUTS[name].keys[0])

export const toldOf = (name: Name) =>
  signsOf(SHORTCUTS[name]).join(' ').replaceAll('Ctrl', 'Control').replaceAll('Cmd', 'Meta')
