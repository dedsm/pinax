import { useId, useMemo, useState } from 'react'
import type {
  FieldShown,
  MeetingShown,
  Neighbour,
  PageScreen as PageShown,
  Sheet,
  WorkRow,
  WorkUnder,
} from '../../generated'
import { addressOf } from '../../shared/address'
import { KindIcon } from '../../shared/kind'
import { Row } from '../../shared/list/row'
import { isShownAlone } from '../../shared/opening/opening'
import { follow } from '../../shared/opening/to'
import { EDGE } from '../../shared/sheet/edge'
import { Lead } from '../../shared/sheet/lead'
import { Above, Beside, ITEMS, LONG, Laid, Titled } from '../../shared/sheet/sheet'
import styles from '../../shared/sheet/sheet.module.css'
import { More, Within, isMarkedItself, useCut } from '../../shared/text/cut'
import { Marked } from '../../shared/text/mark'
import { Pieces, designed } from '../../shared/text/pieces'
import { Button, CounterLabel, Heading, Link, Stack, Text } from '../../ui'
import {
  CloseButton,
  DecisionButton,
  Earlier,
  MeetingBand,
  NotesBox,
  NotesNotSaved,
  Talked,
  ToCome,
  TopicBox,
  Undated,
  Unplanned,
  namesOf,
  ticksOf,
} from '../meetings'
import { Due, Everything, Gathered, OtherReviews, Performance } from '../reviews'
import { NotStarted, PageSessions, SessionsOff, useWhyOff } from '../sessions'
import { TasksUnder } from '../tasks'
import { MilestoneButton, StepButton, isOpen, milestonesOf } from '../work'
import { Facts } from './facts'
import { History } from './history'
import { type Around, Bar, type Part, Sections, type Stop, partsOf } from './sections'

const ROWS = 8
const NEAR = 6
export const HISTORY = 'History'
export const PEOPLE = 'People'
export const MENTIONED = 'Mentioned in'

function Work({
  count,
  rows,
  held,
  finished,
  name,
  id,
  isOverTasks,
}: WorkUnder & { id: string; isOverTasks: boolean }) {
  const [all, setAll] = useState(false)
  const { shown, ...more } = useCut(rows, ROWS, isMarkedItself)
  const isOpened = all || finished.some(isMarkedItself)
  const listed = (of: WorkRow[]) =>
    of.length > 0 && (
      <ul aria-labelledby={id} className={styles.Rows}>
        {of.map(({ row, mark }) => (
          <li key={row.path} className={isOverTasks ? `${styles.Row} ${styles.OverTasks}` : styles.Row}>
            <Marked mark={mark} page={row.path ?? undefined}>
              <Row {...row} />
            </Marked>
          </li>
        ))}
      </ul>
    )
  return (
    <section className={styles.Section}>
      <Titled id={id} name={name}>
        <CounterLabel>{count}</CounterLabel>
      </Titled>
      {listed(shown)}
      <More {...more} />
      {held !== null && (
        <Text as="p" size="medium" className={styles.More}>
          {held}
        </Text>
      )}
      {isOpened && listed(finished)}
      {!isOpened && finished.length > 0 && (
        <Button variant="invisible" onClick={() => setAll(true)}>{`Show ${finished.length} finished`}</Button>
      )}
    </section>
  )
}

function Details({ of }: { of: FieldShown[] }) {
  const id = useId()
  const { shown, ...more } = useCut(of, NEAR, isMarkedItself)
  if (of.length === 0) return null
  return (
    <Beside id={id} name="Details">
      <dl className={styles.Fields}>
        {shown.flatMap(({ name, value, mark }) => [
          <dt key={name} className={styles.Muted}>
            <Text size="medium">{name}</Text>
          </dt>,
          <dd key={`${name}:`} className={styles.Value}>
            <Marked mark={mark}>
              <Text size="medium" className={styles.Line}>
                <Pieces of={value} />
              </Text>
            </Marked>
          </dd>,
        ])}
      </dl>
      <More {...more} />
    </Beside>
  )
}

function Near({ name, of }: { name: string; of: Neighbour[] }) {
  const id = useId()
  const { shown, ...more } = useCut(of, NEAR, isMarkedItself)
  if (of.length === 0) return null
  return (
    <Beside id={id} name={name}>
      <ul aria-labelledby={id} className={styles.Near}>
        {shown.map(({ page, kind, said, mark }) => {
          return (
            <li key={page.path}>
              <Marked mark={mark} page={page.path}>
                <Link href={addressOf(page.path)} onClick={follow} className={styles.Neighbour}>
                  <span className={styles.Icon}>
                    <KindIcon kind={kind} />
                  </span>
                  <span className={styles.About}>
                    <Text size="medium" className={styles.Line}>
                      {page.title}
                    </Text>{' '}
                    {said !== null && (
                      <Text size="small" className={`${styles.Line} ${styles.Muted}`}>
                        {said}
                      </Text>
                    )}
                  </span>
                </Link>
              </Marked>
            </li>
          )
        })}
      </ul>
      <More {...more} />
    </Beside>
  )
}

type PaneProps = Pick<Sheet, 'details' | 'people' | 'mentions' | 'performance' | 'review' | 'meeting'>

function isBare({ details, people, mentions, performance, review, meeting }: PaneProps) {
  const near = [details, people, mentions, review?.others ?? [], meeting?.earlier ?? []]
  return near.every(({ length }) => length === 0) && performance === null
}

export function paneOf(sheet: Sheet, missing: string | null) {
  const off = sheet.review?.finished ? null : missing
  return { off, isThere: !isBare(sheet) || off !== null }
}

type PaneShown = PaneProps & { off: string | null }

const Pane = ({ details, people, mentions, performance, review, meeting, off }: PaneShown) => (
  <div className={styles.Pane}>
    <Details of={details} />
    {performance && (
      <Beside name="Performance">
        <Performance {...performance} />
      </Beside>
    )}
    {review && review.others.length > 0 && <OtherReviews of={review.others} />}
    {meeting && <Earlier of={meeting.earlier} />}
    <Near name={PEOPLE} of={people} />
    <Near name={MENTIONED} of={mentions} />
    {off !== null && <SessionsOff why={off} />}
  </div>
)

function Header({ address, title, retitled, sheet }: SheetPageProps) {
  const { above, change, facts, kind, meeting, named, review } = sheet
  return (
    <header>
      <Marked mark={above.mark}>
        <Above pages={above.pages} />
      </Marked>
      <div className={styles.Named}>
        <span className={styles.Tile}>
          <KindIcon kind={kind} size={24} aria-label={named} />
        </span>
        <div className={styles.Title}>
          <Marked mark={retitled}>
            <Heading as="h1" className={title.length > LONG ? styles.Long : undefined}>
              {title}
            </Heading>
          </Marked>
        </div>
        <div className={styles.Session}>
          {meeting?.closes && <CloseButton path={meeting.path} title={title} closes={meeting.closes} />}
          <PageSessions address={address} isFinished={review?.finished} />
        </div>
      </div>
      <NotStarted address={address} />
      <Facts change={change} facts={facts} />
    </header>
  )
}

const topicsOf = ({ path, counted, ticks, adds }: MeetingShown, address: string): Around => ({
  beside: counted !== null && <CounterLabel>{counted}</CounterLabel>,
  after: adds && <TopicBox adds={adds} address={address} />,
  ticks: ticks ? ticksOf(path) : undefined,
})

const decidedAt = ({ path }: MeetingShown, title: string): Around => ({
  beside: (
    <div className={styles.Adds}>
      <DecisionButton path={path} title={title} />
    </div>
  ),
  isWhole: true,
  ends: true,
})

export interface SheetPageProps extends Pick<PageShown, 'title' | 'retitled'> {
  address: string
  sheet: Sheet
}

export function SheetPage(props: SheetPageProps) {
  const { address, title, sheet } = props
  const { body, change, history, meeting, milestones, next, review, saved, summary, talking, tasks, to_come } = sheet
  const { undated, unplanned, work } = sheet
  const base = useId()
  const { opening, before, after, stops, under, stands } = useMemo(() => {
    const at = work?.at ?? talking?.at ?? body.length
    const { opening, parts: before } = partsOf(body.slice(0, at))
    const { parts: after } = partsOf(body.slice(at))
    const under = [...(work ? [work.name] : []), ...(tasks ? [tasks.name] : [])]
    const between = [...under, ...(talking ? namesOf(talking) : [])]
    const names = [...before.map(({ name }) => name), ...between, ...after.map(({ name }) => name)]
    const all = history.length > 0 ? [...names, HISTORY] : names
    const stops: Stop[] = all.map((name, nth) => ({ id: `${base}${nth}`, name }))
    return {
      opening,
      before,
      after,
      stops,
      under: before.length + under.length,
      stands: before.length + between.length,
    }
  }, [base, body, history, talking, tasks, work])
  const ids = stops.map(({ id }) => id)
  const missing = useWhyOff()
  const { off, isThere } = paneOf(sheet, missing)
  const pane = isThere && <Pane {...sheet} off={off} />
  const at = (place?: number | null) => (typeof place === 'number' ? body[place] : undefined)
  const around = ({ head }: Part): Around => {
    if (review && head === at(review.at)) return { before: <Gathered {...review} /> }
    if (meeting && head === at(meeting.topics)) return topicsOf(meeting, address)
    if (meeting?.notes && head === at(meeting.notes.at))
      return { holds: [], after: <NotesBox {...meeting.notes} path={meeting.path} /> }
    if (milestones && head === at(milestones.at))
      return { milestones: milestonesOf(milestones.path), after: <MilestoneButton path={milestones.path} /> }
    if (meeting && head === at(meeting.decided)) return decidedAt(meeting, title)
    return {}
  }
  return (
    <Stack as="main" gap="none" padding={EDGE} className={`${styles.Page} ${isShownAlone() ? styles.Broad : ''}`}>
      <Header {...props} />
      <Bar stops={stops} />
      <Laid pane={pane} beside="Beside the page" isWide={isShownAlone()}>
        {next && (
          <Lead
            label={next.is_set ? 'Next step' : null}
            isOneLine={!next.is_set && next.mark === null}
            action={isOpen(change) && !change.open.stays && <StepButton change={change} />}
          >
            <Marked mark={next.mark}>
              <Text weight="semibold">
                <Pieces of={next.said} />
              </Text>
            </Marked>
          </Lead>
        )}
        {to_come && <ToCome {...to_come} address={address} />}
        {unplanned && <Unplanned {...unplanned} address={address} />}
        {undated && <Undated {...undated} />}
        {meeting?.lead && <MeetingBand {...meeting.lead} />}
        {review?.due && <Due {...review.due} />}
        <div className={`${styles.Text} ${designed}`}>
          {summary && (
            <Marked mark={summary.mark}>
              <Text as="p" className={styles.Summary}>
                <Pieces of={summary.said} />
              </Text>
            </Marked>
          )}
          {saved && <Everything rows={saved} />}
          {opening.length > 0 && (
            <div className={styles.Section}>
              <Within value={{ first: ITEMS }}>
                <Pieces of={opening} />
              </Within>
            </div>
          )}
          {meeting && meeting.notes === null && <NotesNotSaved path={meeting.path} />}
          <Sections
            before={before}
            after={after}
            ids={[...ids.slice(0, before.length), ...ids.slice(stands)]}
            around={around}
          >
            {work && <Work {...work} id={ids[before.length] ?? ''} isOverTasks={!!tasks} />}
            {tasks && <TasksUnder {...tasks} id={ids[under - 1] ?? ''} />}
            {talking && <Talked {...talking} ids={ids.slice(under, stands)} address={address} />}
          </Sections>
          {history.length > 0 && (
            <section className={styles.Section}>
              <Titled id={ids.at(-1) ?? ''} name={HISTORY} />
              <History of={history} named={ids.at(-1) ?? ''} />
            </section>
          )}
        </div>
      </Laid>
    </Stack>
  )
}
