import '@xterm/xterm/css/xterm.css'
import { type ITheme, Terminal } from '@xterm/xterm'
import { useEffect, useRef } from 'react'
import { isLeftToTheBrowser, isPressed } from '../../shared/shortcuts'
import { styleWithinThePolicy } from './policy'
import { type Shown, join, sessionsSeen } from './sessions'
import styles from './terminal.module.css'

styleWithinThePolicy()

const ANSI = ['black', 'red', 'green', 'yellow', 'blue', 'magenta', 'cyan', 'white'] as const

function themeAt(place: HTMLElement): ITheme {
  const held = getComputedStyle(place)
  const token = (name: string) => held.getPropertyValue(name).trim()
  const bright = (name: string) => `bright${name[0]?.toUpperCase()}${name.slice(1)}`
  return {
    background: token('--bgColor-default'),
    foreground: token('--fgColor-default'),
    cursor: token('--fgColor-default'),
    cursorAccent: token('--bgColor-default'),
    selectionBackground: token('--selection-bgColor'),
    ...Object.fromEntries(
      ANSI.flatMap((name) => [
        [name, token(`--color-ansi-${name}`)],
        [bright(name), token(`--color-ansi-${name}-bright`)],
      ]),
    ),
  }
}

const SCROLLBAR = 14

// D-031
function sizeIn(place: HTMLElement, font: string) {
  const pen = new OffscreenCanvas(1, 1).getContext('2d')
  if (!pen) return null
  pen.font = font
  const { width, fontBoundingBoxAscent, fontBoundingBoxDescent } = pen.measureText('W')
  const height = Math.ceil((fontBoundingBoxAscent + fontBoundingBoxDescent) * devicePixelRatio) / devicePixelRatio
  const cols = Math.floor((place.clientWidth - SCROLLBAR) / width)
  const rows = Math.floor(place.clientHeight / height)
  return cols > 1 && rows > 0 ? { cols, rows } : null
}

// D-042
const asPasted = (text: string) => text.replace(/\r\n?|\n/g, '\r').replace(/(?![\t\r])\p{Cc}/gu, '')

const ALT_ENTER = '\x1b\r'

const CTRL_N = '\x0e'

const OWN_KEYS = ['leave', 'newLine', 'copy', 'controlN'] as const

function drawnIn(place: HTMLElement, shown: Shown, leave: () => void) {
  const { fontFamily, fontSize } = getComputedStyle(place)
  const terminal = new Terminal({
    fontFamily,
    fontSize: parseFloat(fontSize),
    scrollback: 5000,
    theme: themeAt(place),
  })
  const fit = () => {
    const size = sizeIn(place, `${terminal.options.fontSize}px ${fontFamily}`)
    if (size) terminal.resize(size.cols, size.rows)
  }
  let untilWhole: (() => void)[] | null = []
  const inTurn = (act: () => void) => (untilWhole?.length ? untilWhole.push(act) : act())
  const whole = () => {
    const kept = untilWhole ?? []
    untilWhole = null
    kept.forEach((act) => act())
  }
  const pasted = (event: ClipboardEvent) => {
    event.preventDefault()
    event.stopPropagation()
    const text = asPasted(event.clipboardData?.getData('text/plain') ?? '')
    const paste = () => terminal.paste(text)
    if (untilWhole) untilWhole.push(paste)
    else paste()
  }
  place.addEventListener('paste', pasted, { capture: true })
  const own = {
    leave,
    newLine: () => terminal.input(ALT_ENTER),
    copy: () => {
      if (terminal.hasSelection()) void navigator.clipboard.writeText(terminal.getSelection())
    },
    controlN: () => terminal.input(CTRL_N),
  }
  terminal.attachCustomKeyEventHandler((event) => {
    if (event.metaKey) return false
    const pressed = OWN_KEYS.find((name) => isPressed(name, event))
    if (!pressed) return true
    event.preventDefault()
    if (event.type === 'keydown' && !event.repeat) own[pressed]()
    return false
  })
  const kept = (event: KeyboardEvent) => {
    event.stopPropagation()
    if (!isLeftToTheBrowser(event)) event.preventDefault()
  }
  place.addEventListener('keydown', kept)
  terminal.open(place)
  fit()
  const line = join(
    shown,
    terminal,
    (bytes) => terminal.write(new Uint8Array(bytes), () => line.say(`took ${bytes.byteLength}`)),
    () => terminal.write('', whole),
  )
  const typed = new TextEncoder()
  terminal.onData((text) => inTurn(() => line.say(typed.encode(text))))
  terminal.onBinary((bytes) => inTurn(() => line.say(Uint8Array.from(bytes, (byte) => byte.charCodeAt(0)))))
  terminal.onResize(({ cols, rows }) => line.say(`size ${cols} ${rows}`))
  const sized = new ResizeObserver(fit)
  sized.observe(place)
  const dark = matchMedia('(prefers-color-scheme: dark)')
  const themed = () => {
    terminal.options.theme = themeAt(place)
  }
  dark.addEventListener('change', themed)
  if (sessionsSeen().isInFront) terminal.focus()
  return () => {
    dark.removeEventListener('change', themed)
    place.removeEventListener('paste', pasted, { capture: true })
    place.removeEventListener('keydown', kept)
    sized.disconnect()
    line.end()
    terminal.dispose()
  }
}

export function TerminalScreen({ shown, leave }: { shown: Shown; leave: () => void }) {
  const place = useRef<HTMLDivElement>(null)
  const first = useRef({ shown, leave })
  useEffect(() => (place.current ? drawnIn(place.current, first.current.shown, first.current.leave) : undefined), [])
  useEffect(() => {
    if (shown.asked) place.current?.querySelector('textarea')?.focus()
  }, [shown.asked])
  return <div ref={place} className={styles.Screen} />
}
