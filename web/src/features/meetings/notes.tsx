import { type FocusEvent, type KeyboardEvent, useId, useSyncExternalStore } from 'react'
import type { NotesShown } from '../../generated'
import { visitsSeen } from '../../shared/opening/opening'
import { Told } from '../../shared/saving/asked'
import { isStill, onSaving, savingSeen, undo } from '../../shared/saving/saving'
import { Titled } from '../../shared/sheet/sheet'
import { Marked } from '../../shared/text/mark'
import { Button, CheckIcon, Text, Textarea } from '../../ui'
import { leaveNotes, notesPlace, saveNotes } from './changes'
import { isToClose } from './closing'
import { isUnsaved, notesSeen, onNotes, type } from './drafts'
import styles from './notes.module.css'

const LEAST = 5
const MOST = 20

const rowsOf = (text: string) => Math.min(MOST, Math.max(LEAST, text.split('\n').length + 1))

function Kept({ path }: { path: string }) {
  const { line, keeping } = useSyncExternalStore(onSaving, savingSeen)
  const isSaved = line?.draft?.path === path && !isUnsaved(path) && isStill(line, visitsSeen())
  return (
    <div aria-live="polite" className={styles.Kept}>
      {keeping && <Text size="small">Saving…</Text>}
      {!keeping && isSaved && (
        <>
          <CheckIcon className={styles.Good} />
          <Text size="small">Saved</Text>
          {line.undo !== null && (
            <Button size="small" variant="invisible" onClick={undo}>
              Undo
            </Button>
          )}
        </>
      )}
    </div>
  )
}

interface NotesProps extends Pick<NotesShown, 'text' | 'mark'> {
  path: string
  isOpen?: boolean
}

export function NotesBox({ path, text, mark, isOpen = true }: NotesProps) {
  const says = useId()
  const draft = useSyncExternalStore(onNotes, notesSeen).get(path)
  const { beside } = useSyncExternalStore(onSaving, savingSeen)
  const place = notesPlace(path)
  const refused = beside?.place === place && beside.shuts === visitsSeen().shuts ? beside : null
  const isMet = draft !== undefined && draft.met !== null
  const theirs = isOpen && text !== draft?.shown ? text : draft?.was
  const again = <Button onClick={() => saveNotes(path)}>Replace what is there with my words</Button>
  const isPromised = isOpen && !isMet && refused === null
  const left = ({ relatedTarget }: FocusEvent) => {
    if (!isToClose(relatedTarget)) leaveNotes(path)
  }
  const pressed = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey) || event.nativeEvent.isComposing) return
    event.preventDefault()
    saveNotes(path)
  }
  return (
    <>
      <div className={isMet ? styles.Theirs : undefined}>
        {isMet && (
          <>
            <Text as="div" size="small" weight="semibold" className={styles.Muted}>
              What is there now
            </Text>
            <Text as="p" className={styles.Held}>
              {theirs || 'Nothing'}
            </Text>
          </>
        )}
      </div>
      <Textarea
        block
        rows={rowsOf(draft?.typed ?? text)}
        resize="vertical"
        aria-label="Notes"
        aria-describedby={isPromised ? says : undefined}
        placeholder="Write as you talk"
        data-changes={place}
        value={draft?.typed ?? text}
        onChange={(event) => type(path, text, event.target.value)}
        onBlur={left}
        onKeyDown={pressed}
      />
      <div className={styles.Under}>
        {isPromised && (
          <Text id={says} size="small" className={styles.Muted}>
            Kept as soon as you leave the box.
          </Text>
        )}
        <Kept path={path} />
      </div>
      <Told title={refused?.title} why={refused} action={isMet && again} />
      {isMet && refused === null && again}
      {!isMet && <Marked mark={mark} />}
    </>
  )
}

export function NotesNotSaved({ path }: { path: string }) {
  const id = useId()
  useSyncExternalStore(onNotes, notesSeen)
  if (!isUnsaved(path)) return null
  return (
    <section>
      <Titled id={id} name="Your notes, not saved" />
      <NotesBox path={path} text="" mark={null} isOpen={false} />
    </section>
  )
}
