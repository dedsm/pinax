import { type ReactNode, useEffect, useId, useLayoutEffect, useState } from 'react'
import type {
  Counted,
  DueShown,
  EvidenceGroup,
  EvidenceRow,
  Goes,
  GroupOf,
  Performance as Known,
  Lines,
  Neighbour,
  ReviewShown,
} from '../../generated'
import { keysOf } from '../../shared/keys'
import { At } from '../../shared/list/at'
import { To } from '../../shared/opening/to'
import { Lead } from '../../shared/sheet/lead'
import { Beside } from '../../shared/sheet/sheet'
import { More, isMarkedItself, useCut } from '../../shared/text/cut'
import { Marked } from '../../shared/text/mark'
import { Pieces } from '../../shared/text/pieces'
import { AlertIcon, Button, CalendarIcon, CounterLabel, Heading, Text } from '../../ui'
import { evidenceOf } from './evidence'
import styles from './reviews.module.css'

export const OTHERS = 'Other reviews'
const ROWS = 5
const SAVED = 8
const DATES = 15

const firstOf = (of: GroupOf) => (of === 'talks' ? DATES : of === 'saved' ? SAVED : ROWS)

const isThere = ({ mark }: EvidenceRow) => mark?.how !== 'gone'

const rowKeys = (rows: EvidenceRow[]) =>
  keysOf(rows, ({ id, said, page, at }) => id ?? JSON.stringify([said, page, at]))

const Going = ({ path, said }: Goes) => (path === null ? said : <To path={path}>{said}</To>)

export const Due = ({ when, says, mark }: DueShown) => (
  <Lead label={when} icon={<CalendarIcon />}>
    <Marked mark={mark}>
      <Text weight="semibold">{says}</Text>
    </Marked>
  </Lead>
)

function Told({ said, page, whom }: EvidenceRow) {
  const isNamed = said.length > 0
  return (
    <div className={styles.Told}>
      {isNamed && (
        <Text as="div" size="medium" className={styles.Words}>
          <Pieces of={said} />
        </Text>
      )}
      {page && (
        <Text as="div" size={isNamed ? 'small' : 'medium'} className={styles.Words}>
          <Going {...page} />
        </Text>
      )}
      {whom !== null && (
        <Text as="div" size="small" className={`${styles.Words} ${styles.Muted}`}>
          {whom}
        </Text>
      )}
    </div>
  )
}

const Rows = ({ rows, ...named }: { rows: EvidenceRow[]; 'aria-label'?: string; 'aria-labelledby'?: string }) => {
  const keys = rowKeys(rows)
  return (
    <ul {...named} className={styles.Rows}>
      {rows.map((row, nth) => (
        <li key={keys[nth]} className={styles.Row}>
          <Marked mark={row.mark}>
            <div className={styles.Line}>
              <Told {...row} />
              {row.at && <At {...row.at} />}
            </div>
          </Marked>
        </li>
      ))}
    </ul>
  )
}

function Dates({ rows, named }: { rows: EvidenceRow[]; named: string }) {
  const keys = rowKeys(rows)
  return (
    <ul aria-labelledby={named} className={styles.Dates}>
      {rows.map(({ page, mark }, nth) => (
        <li key={keys[nth]}>
          <Marked mark={mark}>
            <Text size="medium">{page && <Going {...page} />}</Text>
          </Marked>
        </li>
      ))}
    </ul>
  )
}

function Group({ of, name, rows }: EvidenceGroup) {
  const id = useId()
  const { shown, ...more } = useCut(rows, firstOf(of), isMarkedItself)
  return (
    <div className={styles.Group}>
      <div className={styles.Head}>
        <Heading as="h3" variant="small" id={id} className={styles.Name}>
          {name}
        </Heading>
        <CounterLabel>{rows.filter(isThere).length}</CounterLabel>
      </div>
      {of === 'talks' ? <Dates rows={shown} named={id} /> : <Rows rows={shown} aria-labelledby={id} />}
      <More {...more} size="small" />
    </div>
  )
}

export const Gathered = ({ groups, unread }: ReviewShown) => (
  <>
    {groups.map((group) => (
      <Group {...group} key={group.of} />
    ))}
    {unread !== null && (
      <Text as="p" size="medium" className={`${styles.Unread} ${styles.Muted}`}>
        <AlertIcon /> <span>{unread}</span>
      </Text>
    )}
  </>
)

export const Everything = ({ rows }: { rows: EvidenceRow[] }) =>
  rows.length > 0 && <Rows rows={rows} aria-label="Everything saved" />

const Others = ({ of, named }: { of: Neighbour[]; named: string }) => (
  <ul aria-labelledby={named} className={styles.Others}>
    {of.map(({ page, said, mark }) => (
      <li key={page.path}>
        <Marked mark={mark} page={page.path}>
          <div className={styles.Line}>
            <Text size="medium">
              <To path={page.path}>{page.title}</To>
            </Text>
            <Text size="medium" className={styles.Muted}>
              {said}
            </Text>
          </div>
        </Marked>
      </li>
    ))}
  </ul>
)

const Fact = ({ name, children }: { name: string; children: ReactNode }) => (
  <div>
    <dt>
      <Text size="small" className={styles.Muted}>
        {name}
      </Text>
    </dt>
    {children}
  </div>
)

function Asked({ lines }: { lines: Lines }) {
  const keys = rowKeys(lines.rows)
  return (
    <>
      {lines.rows.length > 0 && (
        <ul aria-label="Lines of evidence" className={styles.Rows}>
          {lines.rows.map((row, nth) => (
            <li key={keys[nth]} className={styles.Row}>
              <Text as="div" size="small" className={styles.Muted}>
                {row.at?.said}
              </Text>
              <Told {...row} />
            </li>
          ))}
        </ul>
      )}
      <Text as="p" size="medium" className={styles.Ever}>
        <To path={lines.all}>All that was ever saved</To>
      </Text>
    </>
  )
}

function useEvidence(counted: Counted) {
  const [isOpen, setOpen] = useState(false)
  const [lines, setLines] = useState<Lines | 'unread' | null>(null)
  const show = (opens: boolean) => {
    setOpen(opens)
    setLines(null)
  }
  useLayoutEffect(
    () => () => {
      setOpen(false)
      setLines(null)
    },
    [],
  )
  useEffect(() => {
    if (!isOpen) return
    let isAwaited = true
    void evidenceOf(counted.of).then((found) => {
      if (isAwaited) setLines(found ?? 'unread')
    })
    return () => {
      isAwaited = false
    }
  }, [isOpen, counted])
  return { isOpen, lines: isOpen ? lines : null, show }
}

function Saved({ counted }: { counted: Counted }) {
  const { isOpen, lines, show } = useEvidence(counted)
  return (
    <Fact name="Evidence">
      <dd className={styles.Value}>
        <div className={styles.Said}>
          <Text size="medium">{counted.said}</Text>
          <Text size="medium" className={styles.Muted}>
            {counted.last}
          </Text>
        </div>
        <Button size="small" className={styles.Ask} aria-expanded={isOpen} onClick={() => show(!isOpen)}>
          {isOpen ? 'Hide evidence' : 'Show evidence'}
        </Button>
        {lines === 'unread' && (
          <Text as="p" size="medium" className={styles.Muted}>
            The evidence cannot be read now.
          </Text>
        )}
        {lines !== null && lines !== 'unread' && <Asked lines={lines} />}
      </dd>
    </Fact>
  )
}

export const Performance = ({ next, earlier, evidence }: Known) => (
  <dl className={styles.Facts}>
    {next && (
      <Fact name="Next review">
        <dd className={`${styles.Value} ${styles.Said}`}>
          <Text size="medium">
            <Going {...next.on} />
          </Text>
          {next.said !== null && (
            <Text size="medium" className={styles.Muted}>
              {next.said}
            </Text>
          )}
        </dd>
      </Fact>
    )}
    {earlier.length > 0 && (
      <Fact name="Earlier reviews">
        {earlier.map((review) => (
          <dd key={review.path} className={styles.Value}>
            <Text size="medium">
              <Going {...review} />
            </Text>
          </dd>
        ))}
      </Fact>
    )}
    {evidence && <Saved counted={evidence} />}
  </dl>
)

export function OtherReviews({ of }: { of: Neighbour[] }) {
  const id = useId()
  return (
    <Beside id={id} name={OTHERS}>
      <Others of={of} named={id} />
    </Beside>
  )
}
