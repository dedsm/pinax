import type { PageChanged } from '../../generated'

export type Kept = [Element, number][]

export interface Line {
  page: string
  gone: boolean
  mark: HTMLElement | null
}

const topOf = (at: Element) => at.getBoundingClientRect().top

const isInView = (at: Element) => {
  const { top, bottom, height } = at.getBoundingClientRect()
  return height > 0 && bottom > 0 && top < innerHeight
}

export const inView = (): Kept =>
  [...document.querySelectorAll('main *')].filter((at) => isInView(at) && topOf(at) >= 0).map((at) => [at, topOf(at)])

export function stayInPlace(kept: Kept) {
  const still = kept.find(([at]) => at.isConnected)
  if (still) scrollBy(0, topOf(still[0]) - still[1])
}

const known = new WeakSet<Element>()

const isShown = (at: Element) => at.checkVisibility()

export function showTheFirst() {
  const first = [...document.querySelectorAll<HTMLElement>('main [data-marked]')].find(isShown)
  if (first) goTo(first)
}

export function goTo(mark: HTMLElement) {
  mark.scrollIntoView({ block: 'center' })
  mark.querySelector('summary')?.focus({ preventScroll: true })
}

export function toTheTitle() {
  const title = [...document.querySelectorAll<HTMLElement>('h1')].find(isShown)
  if (!title) return
  title.tabIndex = -1
  title.focus({ preventScroll: true })
}

export function linesOf(told: PageChanged[], open: string | null, before: Line[]): Line[] {
  const marks = [...document.querySelectorAll<HTMLElement>('[data-marked]')].filter(
    (at) => isShown(at) && !known.has(at),
  )
  marks.forEach((mark) => known.add(mark))
  const shown = new Set(marks.map((mark) => mark.dataset.marked))
  const far = new Map<string, Line>()
  for (const mark of marks.filter((mark) => !isInView(mark))) {
    const page = open ?? mark.dataset.marked ?? ''
    if (!far.has(page)) far.set(page, { page, gone: false, mark })
  }
  const elsewhere = told
    .filter(({ path }) => path !== open && !shown.has(path))
    .map(({ path, gone }) => ({ page: path, gone, mark: null }))
  const said = [...far.values(), ...elsewhere]
  const kept = before.filter(
    ({ page, mark }) => !said.some((line) => line.page === page) && (mark?.isConnected ?? true),
  )
  return [...kept, ...said]
}
