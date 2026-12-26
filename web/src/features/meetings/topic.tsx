import { type FormEvent, useRef, useState, useSyncExternalStore } from 'react'
import type { TopicBox as Adds, MeetingLead, MeetingUnplanned } from '../../generated'
import { At } from '../../shared/list/at'
import { visitsSeen } from '../../shared/opening/opening'
import { To } from '../../shared/opening/to'
import { Told, onALine } from '../../shared/saving/asked'
import { onSaving, placeOf, savingSeen } from '../../shared/saving/saving'
import { Lead } from '../../shared/sheet/lead'
import { Marked } from '../../shared/text/mark'
import { Button, CheckIcon, CommentDiscussionIcon, PlusIcon, Stack, Text, TextInput } from '../../ui'
import { addTopic } from './changes'
import styles from './topic.module.css'

const ADD_A_TOPIC = 'Add a topic'

export function TopicBox({ adds, address }: { adds: Adds; address: string }) {
  const [words, setWords] = useState('')
  const field = useRef<HTMLInputElement>(null)
  const { beside } = useSyncExternalStore(onSaving, savingSeen)
  const place = placeOf(address, 'topic')
  const isEmpty = words.trim() === ''
  const refused = beside?.place === place && beside.shuts === visitsSeen().shuts ? beside : null
  const save = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const form = event.currentTarget
    if (isEmpty || !(await addTopic(place, adds, words))) return
    setWords((now) => (now === words ? '' : now))
    const { activeElement } = document
    if (activeElement === document.body || form.contains(activeElement)) field.current?.focus({ preventScroll: true })
  }
  return (
    <Stack as="form" gap="none" className={styles.Box} onSubmit={(event) => void save(event)}>
      <div className={styles.Asks}>
        <TextInput
          ref={field}
          block
          aria-label={ADD_A_TOPIC}
          placeholder={ADD_A_TOPIC}
          leadingVisual={PlusIcon}
          data-changes={place}
          value={words}
          onChange={(event) => setWords(onALine(event.target.value))}
        />
        <Button type="submit" disabled={isEmpty}>
          Add
        </Button>
      </div>
      <Told title={refused?.title} why={refused} />
    </Stack>
  )
}

export function Unplanned({ label, of, adds, address }: MeetingUnplanned & { address: string }) {
  return (
    <Lead icon={<CommentDiscussionIcon />}>
      <div className={styles.When}>
        <Text weight="semibold">{label}</Text>
        {of !== null && <To path={of.path}>{of.title}</To>}
      </div>
      <TopicBox adds={adds} address={address} />
    </Lead>
  )
}

export function MeetingBand({ decided, label, at, said, path, mark }: MeetingLead) {
  return (
    <Lead icon={decided ? <CheckIcon /> : <CommentDiscussionIcon />}>
      <Marked mark={mark} page={path ?? undefined}>
        <div className={styles.When}>
          <Text size="small" className={styles.Muted}>
            {label}
          </Text>
          {at && <At {...at} />}
        </div>
        <Text weight="semibold">{path === null ? said : <To path={path}>{said}</To>}</Text>
      </Marked>
    </Lead>
  )
}
