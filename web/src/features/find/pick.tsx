import { useEffect, useId, useState } from 'react'
import type { Among, PageNamed } from '../../generated'
import { KINDS } from '../../shared/kind'
import { WHY } from '../../shared/opening/shut'
import { Button, SelectPanel, TriangleDownIcon } from '../../ui'
import { type Found, foundFor } from './found'
import styles from './pick.module.css'

const NO_PAGE = ''

interface PickProps {
  among: Among
  asks: string
  labelledBy?: string
  picked: PageNamed | null
  unpicked: string
  offersNone?: boolean
  pick: (page: PageNamed | null) => void
}

function itemsOf(found: Found | null, none: string | null) {
  const rows = found && 'rows' in found ? found.rows : []
  const pages = rows.map(({ path, title, kind, line }) => ({
    id: path,
    text: title,
    description: line ?? undefined,
    descriptionVariant: 'block' as const,
    leadingVisual: KINDS[kind],
  }))
  return none === null ? pages : [{ id: NO_PAGE, text: none }, ...pages]
}

function messageOf(found: Found | null) {
  if (found === null) return undefined
  const isShut = 'shut' in found
  const title = isShut ? `${WHY[found.shut].title}.` : (found.note ?? 'No page can be picked.')
  return { title, body: '', variant: isShut ? ('error' as const) : ('empty' as const) }
}

export function PagePicker({ among, asks, labelledBy, picked, unpicked, offersNone = false, pick }: PickProps) {
  const [open, setOpen] = useState(false)
  const [words, setWords] = useState('')
  const [answer, setAnswer] = useState<{ words: string; found: Found } | null>(null)
  const found = answer?.found ?? null
  const button = useId()
  useEffect(() => {
    if (!open) return undefined
    const asking = new AbortController()
    void foundFor(words, among, asking.signal).then((found) => {
      if (!asking.signal.aborted) setAnswer({ words, found })
    })
    return () => asking.abort()
  }, [open, words, among])
  const shown = (next: boolean) => {
    setOpen(next)
    setWords('')
    setAnswer(null)
  }
  const items = itemsOf(found, offersNone && found !== null && words.trim() === '' ? unpicked : null)
  return (
    <SelectPanel
      title={asks}
      inputLabel={asks}
      placeholderText="Title or name"
      open={open}
      onOpenChange={shown}
      loading={answer?.words !== words}
      items={items}
      selected={items.find(({ id }) => id === (picked?.path ?? NO_PAGE))}
      onSelectedChange={(item: { id?: string | number; text?: string } | undefined) => {
        const { id = NO_PAGE, text = '' } = item ?? {}
        if (item) pick(id === NO_PAGE ? null : { path: String(id), title: text })
      }}
      filterValue={words}
      onFilterChange={setWords}
      message={items.length === 0 ? messageOf(found) : undefined}
      showSelectedOptionsFirst={false}
      renderAnchor={(anchor) => (
        <Button
          {...anchor}
          id={button}
          aria-labelledby={labelledBy && `${labelledBy} ${button}`}
          block
          alignContent="start"
          labelWrap={false}
          trailingAction={TriangleDownIcon}
          className={styles.Picked}
        >
          {picked?.title ?? unpicked}
        </Button>
      )}
    />
  )
}
