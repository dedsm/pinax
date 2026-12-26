export interface Left {
  address: string | null
  list: string
  row: string
  next: string | null
  at: number
}

const CONTROLS = '[data-settles], a[href], button'

const rowsOf = (list: Element | undefined) =>
  [...(list?.querySelectorAll<HTMLElement>(':scope > [data-row]') ?? [])].filter((row) => row.querySelector(CONTROLS))

const shown = (selector: string) =>
  [...document.querySelectorAll<HTMLElement>(selector)].filter((at) => at.checkVisibility())

export function leftBy(address: string | null, row: Element | null): Left | null {
  const [list, id] = [row?.closest<HTMLElement>('[data-rows]'), row?.getAttribute('data-row')]
  if (!row || !list || !id) return null
  const rows = rowsOf(list)
  const at = rows.findIndex((other) => other === row)
  return {
    address,
    list: list.dataset.rows ?? '',
    row: id,
    next: rows[at + 1]?.dataset.row ?? null,
    at,
  }
}

export function headingOf(name: string) {
  const heading = shown('[data-heads]').find((at) => at.dataset.heads === name) ?? shown('h1')[0]
  if (heading) heading.tabIndex = -1
  return heading
}

export function focusNear({ list, row, next, at }: Left) {
  const rows = rowsOf(shown('[data-rows]').find(({ dataset }) => dataset.rows === list))
  const named = (id: string | null) => rows.find(({ dataset }) => dataset.row === id)
  const near = named(row) ?? named(next) ?? rows[at] ?? rows.at(-1)
  const within = near?.querySelector<HTMLElement>('[data-settles]') ?? near?.querySelector<HTMLElement>(CONTROLS)
  ;(within ?? headingOf(list))?.focus({ preventScroll: true })
}
