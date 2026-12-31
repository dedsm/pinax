import {
  Fragment,
  type ReactNode,
  type RefObject,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react'
import type { Caption, Piece } from '../../generated'
import { keysOf } from '../../shared/keys'
import { ITEMS } from '../../shared/sheet/sheet'
import styles from '../../shared/sheet/sheet.module.css'
import { type Milestones, More, type Ticks, Within, useCut } from '../../shared/text/cut'
import { Decisions, decisionOf } from '../../shared/text/known'
import { Marked } from '../../shared/text/mark'
import { Pieces, isMarked, textOf } from '../../shared/text/pieces'
import { Heading, ProgressBar, Text, UnderlineNav } from '../../ui'

const DECISIONS = 5
const UNDER_THE_BAR = 64
const NAME = 60

function short(name: string) {
  const letters = [...name]
  return letters.length > NAME ? `${letters.slice(0, NAME).join('').trimEnd()}…` : name
}

export interface Part {
  name: string
  head: Piece
  holds: Piece[]
}

type HeadingPiece = Extract<Piece, { is: 'heading' }>

export function headingOf(piece: Piece): HeadingPiece | undefined {
  const held = piece.is === 'marked' ? piece.holds[0] : piece
  return held?.is === 'heading' && held.level < 3 ? held : undefined
}

export function partsOf(body: Piece[]): { opening: Piece[]; parts: Part[] } {
  const first = body.findIndex(headingOf)
  const parts: Part[] = []
  for (const piece of first < 0 ? [] : body.slice(first)) {
    const heading = headingOf(piece)
    if (heading) parts.push({ name: textOf(heading.holds), head: piece, holds: [] })
    else parts.at(-1)?.holds.push(piece)
  }
  return { opening: first < 0 ? body : body.slice(0, first), parts }
}

function Said({ caption }: { caption: Caption | null }) {
  if (!caption) return null
  return (
    <Text size="small" className={styles.Caption}>
      {caption.said}
    </Text>
  )
}

function Decided({ of, isWhole, ends }: { of: Piece[]; isWhole: boolean; ends: boolean }) {
  const decisions = of.filter(decisionOf)
  const { shown, ...more } = useCut(decisions, isWhole ? Infinity : DECISIONS, isMarked)
  const seen = of.filter((piece) => !decisionOf(piece) || shown.includes(piece))
  const runs: Piece[][] = []
  for (const piece of seen) {
    const run = runs.at(-1)
    if (run?.[0] && Boolean(decisionOf(run[0])) === Boolean(decisionOf(piece))) run.push(piece)
    else runs.push([piece])
  }
  return (
    <>
      {runs.map((run, at) =>
        run[0] && decisionOf(run[0]) ? <Decisions of={run} ends={ends} key={at} /> : <Pieces of={run} key={at} />,
      )}
      <More {...more} />
    </>
  )
}

export interface Around {
  holds?: Piece[]
  before?: ReactNode
  beside?: ReactNode
  after?: ReactNode
  ticks?: Ticks
  milestones?: Milestones
  isWhole?: boolean
  ends?: boolean
}

export function Section({
  id,
  head,
  holds,
  before,
  beside,
  after,
  ticks,
  milestones,
  isWhole = false,
  ends = false,
}: Part & Around & { id: string }) {
  const heading = headingOf(head)
  const part = heading?.caption?.part
  return (
    <section className={styles.Section}>
      <Marked mark={head.is === 'marked' ? head.mark : null}>
        <div className={`${styles.Head} ${beside ? styles.Counted : ''}`}>
          <Heading as="h2" variant="medium" id={id} className={styles.Jump}>
            <Pieces of={heading?.holds ?? []} />
          </Heading>
          <Said caption={heading?.caption ?? null} />
          {beside}
        </div>
      </Marked>
      {part && (
        <ProgressBar
          aria-label="Milestones reached"
          progress={(100 * part.done) / part.of}
          bg="done.emphasis"
          barSize="small"
          className={milestones && holds[0]?.is === 'steps' ? '' : styles.Progress}
        />
      )}
      {before}
      <Within value={{ first: ITEMS, named: id, ticks, milestones }}>
        {holds.some(decisionOf) ? <Decided of={holds} isWhole={isWhole} ends={ends} /> : <Pieces of={holds} />}
      </Within>
      {after}
    </section>
  )
}

interface SectionsProps {
  before: Part[]
  after: Part[]
  ids: string[]
  around: (part: Part) => Around
  children: ReactNode
}

export const Sections = ({ before, after, ids, around, children }: SectionsProps) => {
  const of = [...before, ...after]
  const keys = keysOf(of, ({ name }) => name)
  const sections = of.map((part, at) => <Section {...part} {...around(part)} id={ids[at] ?? ''} key={keys[at]} />)
  return [
    ...sections.slice(0, before.length),
    <Fragment key=" between">{children}</Fragment>,
    ...sections.slice(before.length),
  ]
}

export interface Stop {
  id: string
  name: string
}

function readAt(stops: Stop[], edge: number) {
  const tops = stops.map(({ id }) => ({
    id,
    top: document.getElementById(id)?.getBoundingClientRect().top ?? Infinity,
  }))
  const isAtEnd = scrollY > 0 && innerHeight + scrollY >= document.documentElement.scrollHeight - 1
  return (isAtEnd ? tops : tops.filter(({ top }) => top <= edge)).at(-1)?.id ?? null
}

// D-042
function isCutForNothing(bar: HTMLElement) {
  const list = bar.querySelector('ul')
  if (!list || list.clientWidth === bar.clientWidth) return false
  const widths = [...list.children].map((at) => at.getBoundingClientRect().width)
  const gaps = parseFloat(getComputedStyle(list).columnGap) * (list.querySelectorAll('a').length - 1)
  return widths.reduce((all, width) => all + width, gaps) <= bar.getBoundingClientRect().width
}

function useDrawnWhole(bar: RefObject<HTMLElement | null>, stops: Stop[]) {
  const [drawn, setDrawn] = useState(0)
  const focused = useRef<string | null>(null)
  const look = useCallback(() => {
    if (!bar.current || !isCutForNothing(bar.current)) return
    const at = document.activeElement
    focused.current = bar.current.contains(at) ? (at?.getAttribute('href') ?? null) : null
    setDrawn((times) => times + 1)
  }, [bar])
  useLayoutEffect(look, [look, stops])
  useEffect(() => {
    if (!bar.current) return undefined
    const sized = new ResizeObserver(look)
    sized.observe(bar.current)
    return () => sized.disconnect()
  }, [bar, look])
  useLayoutEffect(() => {
    const links = [...(bar.current?.querySelectorAll('a') ?? [])]
    links.find((link) => link.getAttribute('href') === focused.current)?.focus({ preventScroll: true })
    focused.current = null
  }, [bar, drawn])
  return drawn
}

function Links({ stops }: { stops: Stop[] }) {
  const [read, setRead] = useState<string | null>(null)
  const bar = useRef<HTMLDivElement>(null)
  const jumped = useRef<number | null>(null)
  const drawn = useDrawnWhole(bar, stops)
  useEffect(() => {
    const look = () => {
      if (jumped.current === scrollY) return
      jumped.current = null
      setRead(readAt(stops, (bar.current?.getBoundingClientRect().bottom ?? 0) + UNDER_THE_BAR))
    }
    addEventListener('scroll', look, { passive: true })
    return () => removeEventListener('scroll', look)
  }, [stops])
  const at = stops.some(({ id }) => id === read) ? read : stops[0]?.id
  const goTo = (id: string) => {
    document.getElementById(id)?.scrollIntoView()
    jumped.current = scrollY
    setRead(id)
  }
  return (
    <div className={styles.Bar} ref={bar} data-sticks>
      <UnderlineNav key={drawn} aria-label="Sections" variant="flush">
        {stops.map(({ id, name }) => (
          <UnderlineNav.Item
            {...(short(name) !== name && { title: name, 'aria-label': name })}
            key={id}
            href={`#${id}`}
            aria-current={id === at ? 'location' : undefined}
            onSelect={(event) => {
              event.preventDefault()
              goTo(id)
            }}
          >
            {short(name)}
          </UnderlineNav.Item>
        ))}
      </UnderlineNav>
    </div>
  )
}

export const Bar = ({ stops }: { stops: Stop[] }) => stops.length > 1 && <Links stops={stops} />
