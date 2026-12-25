import { type FormEvent, useContext, useId, useRef, useState, useSyncExternalStore } from 'react'
import { addTopic, changingSeen, onChanging, placeOf, tickPlace, tickTopic } from '../changing'
import type { MeetingLead, MeetingUnplanned, Piece, TopicBox as Adds } from '../generated'
import { keysOf } from '../keys'
import { visitsSeen } from '../opening'
import {
  Button,
  CheckCircleIcon,
  CheckIcon,
  Checkbox,
  CircleIcon,
  CommentDiscussionIcon,
  PlusIcon,
  Stack,
  Text,
  TextInput,
  XIcon,
} from '../ui'
import { Told, onALine } from './asked'
import { At } from './at'
import { Within } from './cut'
import { Lead } from './lead'
import { Marked, lifted } from './mark'
import { Pieces } from './pieces'
import { To } from './to'
import styles from './topic.module.css'

type Topic = Extract<Piece, { is: 'topic' }>

function Stands({ topic, ticked, struck, titled }: Topic & { titled: string }) {
  const { ticks } = useContext(Within)
  if (struck) return <XIcon className={styles.Muted} />
  if (ticks !== undefined)
    return (
      <Checkbox
        checked={ticked}
        aria-labelledby={titled}
        data-changes={tickPlace(ticks, topic)}
        onChange={() => tickTopic(ticks, topic, !ticked)}
      />
    )
  if (ticked) return <CheckCircleIcon aria-label="Talked about" className={styles.Done} />
  return <CircleIcon className={styles.Muted} />
}

function TopicRow(piece: Topic) {
  const titled = useId()
  const { mark, holds } = lifted(piece.holds)
  const [line, ...under] = holds
  const isThere = mark?.how !== 'gone'
  const said = line && <Pieces of={[line]} />
  return (
    <li className={styles.Topic}>
      {isThere && (
        <span className={styles.Stands}>
          <Stands {...piece} titled={titled} />
        </span>
      )}
      <div className={styles.Said}>
        <Marked mark={mark}>
          <div id={titled} className={piece.struck ? styles.Muted : undefined}>
            {piece.struck ? <del>{said}</del> : said}
          </div>
          {piece.carried !== null && (
            <Text as="div" size="small" className={styles.Muted}>
              {piece.carried}
            </Text>
          )}
          {under.length > 0 && (
            <div className={styles.Under}>
              <Pieces of={under} />
            </div>
          )}
        </Marked>
      </div>
    </li>
  )
}

const nameOf = (piece: Piece) => (piece.is === 'topic' ? piece.topic : '')

export function Topics({ holds }: Extract<Piece, { is: 'topics' }>) {
  const { named } = useContext(Within)
  const keys = keysOf(holds, nameOf)
  return (
    <ul aria-labelledby={named} className={styles.Topics}>
      {holds.map((piece, at) => piece.is === 'topic' && <TopicRow {...piece} key={keys[at]} />)}
    </ul>
  )
}

const ADD_A_TOPIC = 'Add a topic'

export function TopicBox({ adds, address }: { adds: Adds; address: string }) {
  const [words, setWords] = useState('')
  const field = useRef<HTMLInputElement>(null)
  const { beside } = useSyncExternalStore(onChanging, changingSeen)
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
      <Told title={refused?.title} said={refused?.said ?? null} />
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
