import { Fragment, type ReactNode, useEffect, useRef, useState } from 'react'
import type { Caption, Piece } from '../generated'
import { keysOf } from '../keys'
import { Heading, ProgressBar, Text, UnderlineNav } from '../ui'
import { More, Within, useCut } from './cut'
import { Decisions, decisionOf } from './known'
import { Marked } from './mark'
import { Pieces, isMarked, textOf } from './pieces'
import styles from './sheet.module.css'

export const ITEMS = 12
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

export const Titled = ({ id, name, children }: { id: string; name: ReactNode; children?: ReactNode }) => (
  <div className={`${styles.Head} ${children ? styles.Counted : ''}`}>
    <Heading as="h2" variant="medium" id={id} className={styles.Jump}>
      {name}
    </Heading>
    {children}
  </div>
)

export interface Around {
  holds?: Piece[]
  before?: ReactNode
  beside?: ReactNode
  after?: ReactNode
  ticks?: string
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
          className={styles.Progress}
        />
      )}
      {before}
      <Within value={{ first: ITEMS, named: id, ticks }}>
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

export function Bar({ stops }: { stops: Stop[] }) {
  const [read, setRead] = useState<string | null>(null)
  const bar = useRef<HTMLDivElement>(null)
  const jumped = useRef<number | null>(null)
  useEffect(() => {
    const look = () => {
      if (jumped.current === scrollY) return
      jumped.current = null
      setRead(readAt(stops, (bar.current?.getBoundingClientRect().bottom ?? 0) + UNDER_THE_BAR))
    }
    addEventListener('scroll', look, { passive: true })
    return () => removeEventListener('scroll', look)
  }, [stops])
  if (stops.length < 2) return null
  const at = stops.some(({ id }) => id === read) ? read : stops[0]?.id
  const goTo = (id: string) => {
    document.getElementById(id)?.scrollIntoView()
    jumped.current = scrollY
    setRead(id)
  }
  return (
    <div className={styles.Bar} ref={bar} data-sticks>
      <UnderlineNav aria-label="Sections" variant="flush">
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
