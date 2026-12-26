import { type KeyboardEvent, useEffect, useId, useLayoutEffect, useRef, useState } from 'react'
import { flushSync } from 'react-dom'
import type { SideWords } from '../../generated'
import { addressOf } from '../../shared/address'
import { KindIcon } from '../../shared/kind'
import { go } from '../../shared/opening/opening'
import { WHY } from '../../shared/opening/shut'
import { isPressed } from '../../shared/shortcuts'
import { ActionList, Button, Dialog, SearchIcon, Text, TextInput } from '../../ui'
import styles from './find.module.css'
import { type Found, foundFor } from './found'

const rowsOf = (found: Found | null) => (found && 'rows' in found ? found.rows : [])

const noteOf = (found: Found) => ('shut' in found ? `${WHY[found.shut].title}.` : found.note)

interface FindProps {
  store: SideWords
  close: () => void
  capture: (words: string) => void
}

export function FindScreen({ store, close, capture }: FindProps) {
  const [words, setWords] = useState('')
  const [answer, setAnswer] = useState<Found | null>(null)
  const [at, setAt] = useState<number | null>(null)
  const field = useRef<HTMLInputElement>(null)
  const isEntered = useRef(false)
  const isKept = useRef(false)
  const named = useId()
  const rows = rowsOf(answer)
  const idOf = (row: number) => `${named}-${row}`
  const chosen = at === null ? undefined : idOf(at)

  const open = (path: string) => {
    close()
    go(addressOf(path))
  }
  const answered = (found: Found) => {
    const next = rowsOf(found)
    const held = isKept.current && at !== null ? next.findIndex(({ path }) => path === rows[at]?.path) : -1
    const first = next.length > 0 && words.trim() ? 0 : null
    const to = held < 0 ? first : held
    if (isEntered.current && to !== null && next[to]) return open(next[to].path)
    isEntered.current = false
    isKept.current = true
    flushSync(() => {
      setAnswer(found)
      setAt(to)
    })
  }
  const latest = useRef(answered)
  useLayoutEffect(() => {
    latest.current = answered
  })
  useEffect(() => {
    const asking = new AbortController()
    void foundFor(words, 'all', asking.signal).then((found) => {
      if (!asking.signal.aborted) latest.current(found)
    })
    return () => asking.abort()
  }, [words, store])
  useLayoutEffect(() => {
    if (chosen) document.getElementById(chosen)?.scrollIntoView({ block: 'nearest' })
  }, [chosen])

  const typed = (next: string) => {
    isEntered.current = false
    isKept.current = false
    setWords(next)
  }
  const choose = (by: 1 | -1) => {
    if (rows.length === 0) return
    isKept.current = true
    const from = at ?? (by === 1 ? -1 : rows.length)
    setAt((from + by + rows.length) % rows.length)
  }
  const enter = () => {
    if (!isKept.current) isEntered.current = true
    else if (at !== null && rows[at]) open(rows[at].path)
  }
  const pressed = (event: KeyboardEvent) => {
    if (isPressed('next', event.nativeEvent)) choose(1)
    else if (isPressed('previous', event.nativeEvent)) choose(-1)
    else if (isPressed('open', event.nativeEvent)) enter()
    else return
    event.preventDefault()
  }

  const heading = answer && 'heading' in answer ? answer.heading : null
  const note = answer && noteOf(answer)
  const isNone = answer !== null && 'none' in answer && answer.none && words.trim() !== ''
  return (
    <Dialog
      title="Find a page"
      width="xlarge"
      align="top"
      position={{ narrow: 'fullscreen', regular: 'center' }}
      initialFocusRef={field}
      onClose={close}
    >
      <TextInput
        ref={field}
        block
        size="large"
        role="combobox"
        aria-label="Title or name"
        aria-expanded={rows.length > 0}
        aria-controls={rows.length > 0 ? named : undefined}
        aria-activedescendant={chosen}
        aria-autocomplete="list"
        autoComplete="off"
        spellCheck={false}
        placeholder="Title or name"
        leadingVisual={SearchIcon}
        value={words}
        onChange={(event) => typed(event.target.value)}
        onKeyDown={pressed}
      />
      {heading !== null && (
        <Text as="p" size="small" className={styles.Heading}>
          {heading}
        </Text>
      )}
      {rows.length > 0 && (
        <ActionList
          id={named}
          role="listbox"
          aria-label="Pages"
          variant="full"
          disableFocusZone
          className={styles.Rows}
        >
          {rows.map(({ title, path, kind, line }, row) => (
            <ActionList.Item
              key={path}
              id={idOf(row)}
              role="option"
              tabIndex={-1}
              selected={row === at}
              active={row === at}
              onSelect={() => open(path)}
            >
              <ActionList.LeadingVisual>
                <KindIcon kind={kind} />
              </ActionList.LeadingVisual>
              <span className={styles.Row}>
                {title}{' '}
                {line !== null && (
                  <Text size="small" className={styles.Line}>
                    {line}
                  </Text>
                )}
              </span>
            </ActionList.Item>
          ))}
        </ActionList>
      )}
      <Text as="p" size="medium" role="status" className={note ? styles.Note : styles.Quiet}>
        {note}
      </Text>
      {isNone && (
        <Button className={styles.Capture} onClick={() => capture(words)}>
          Capture these words
        </Button>
      )}
    </Dialog>
  )
}
