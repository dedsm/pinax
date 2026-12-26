import { useId, useRef, useState } from 'react'
import type { InboxWords, NoteWords } from '../../generated'
import listStyles from '../../shared/list/list.module.css'
import {
  ActionList,
  ActionMenu,
  Blankslate,
  Button,
  Heading,
  InboxIcon,
  PageLayout,
  ProjectIcon,
  Text,
  TrashIcon,
} from '../../ui'
import { PagePicker } from '../find'
import { type Note, askToStart, fileNote } from './changes'
import styles from './inbox.module.css'

const isRead = (note: NoteWords): note is Note => note.mark !== null

function Filing({ note, words }: { note: Note; words: string }) {
  const [page, setPage] = useState(note.about)
  const at = useRef<HTMLDivElement>(null)
  const belongs = useId()
  const row = () => at.current?.closest('[data-row]') ?? null
  return (
    <div ref={at} className={styles.Filing}>
      <span id={belongs} hidden>
        It belongs to
      </span>
      <div className={styles.Page}>
        <PagePicker
          among="notes"
          asks="Which page?"
          labelledBy={page === null ? undefined : belongs}
          picked={page}
          unpicked="Where does it belong?"
          pick={setPage}
        />
      </div>
      <Button
        disabled={page === null}
        aria-describedby={words}
        onClick={() => page && fileNote(row(), note, { history: page.path })}
      >
        Add to its history
      </Button>
      <ActionMenu>
        <ActionMenu.Button variant="invisible" aria-describedby={words}>
          Something else
        </ActionMenu.Button>
        <ActionMenu.Overlay>
          <ActionList>
            <ActionList.Item onSelect={() => askToStart(row(), note)}>
              <ActionList.LeadingVisual>
                <ProjectIcon />
              </ActionList.LeadingVisual>
              Start a project from it
            </ActionList.Item>
            <ActionList.Divider />
            <ActionList.Item onSelect={() => fileNote(row(), note, 'off')}>
              <ActionList.LeadingVisual>
                <TrashIcon />
              </ActionList.LeadingVisual>
              Take it off
            </ActionList.Item>
          </ActionList>
        </ActionMenu.Overlay>
      </ActionMenu>
    </div>
  )
}

function Row({ note }: { note: NoteWords }) {
  const words = useId()
  return (
    <li data-row={note.path} className={`${listStyles.Row} ${styles.Row}`}>
      <Text as="p" id={words} className={styles.Words}>
        {note.text}
      </Text>
      <Text as="p" size="small" className={`${styles.When} ${listStyles.Muted}`}>
        {note.when}
      </Text>
      {isRead(note) && <Filing note={note} words={words} />}
    </li>
  )
}

export const InboxScreen = ({ title, says, none, notes }: InboxWords) => (
  <PageLayout containerWidth="large" rowGap="normal">
    <PageLayout.Header>
      <Heading as="h1" data-heads={title}>
        {title}
      </Heading>
      {says !== null && (
        <Text as="p" className={`${styles.Says} ${listStyles.Muted}`}>
          {says}
        </Text>
      )}
    </PageLayout.Header>
    <PageLayout.Content>
      {none === null ? (
        <ul aria-label={title} data-rows={title} className={listStyles.Sheet}>
          {notes.map((note) => (
            <Row key={`${note.path} ${note.mark}`} note={note} />
          ))}
        </ul>
      ) : (
        <Blankslate>
          <Blankslate.Visual>
            <InboxIcon size={24} />
          </Blankslate.Visual>
          <Blankslate.Heading as="h2">{none}</Blankslate.Heading>
        </Blankslate>
      )}
    </PageLayout.Content>
  </PageLayout>
)
