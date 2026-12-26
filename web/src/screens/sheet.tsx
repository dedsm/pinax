import { type ReactNode, useId, useMemo, useState, useSyncExternalStore } from 'react'
import { isOpen } from '../changing'
import type {
  Changeable,
  EarlierMeeting,
  FactOf,
  FactShown,
  FieldShown,
  MeetingShown,
  Neighbour,
  PageNamed,
  PageScreen as PageShown,
  Sheet,
  WorkUnder,
} from '../generated'
import { keysOf } from '../keys'
import { addressOf } from '../opening'
import { onSessions, sessionsSeen } from '../sessions'
import {
  AlertIcon,
  ArchiveIcon,
  Breadcrumbs,
  Button,
  CalendarIcon,
  CheckCircleIcon,
  CounterLabel,
  FileIcon,
  Heading,
  HistoryIcon,
  IssueDraftIcon,
  IterationsIcon,
  Label,
  Link,
  PageLayout,
  PersonIcon,
  PulseIcon,
  Stack,
  BlockedIcon,
  TelescopeIcon,
  Text,
} from '../ui'
import { CloseButton } from './closing'
import { DateFact, FocusFact, StatusFact, StepButton } from './change'
import { More, Within, isMarkedItself, useCut } from './cut'
import { DecisionButton } from './decision'
import { EDGE } from './edge'
import { History } from './known'
import { Lead } from './lead'
import { Row } from './list'
import { Marked } from './mark'
import { NotesBox, NotesNotSaved } from './notes'
import { Pieces, designed } from './pieces'
import { Due, Everything, Gathered, Others, Performance } from './reviews'
import { type Around, Bar, ITEMS, type Part, Sections, type Stop, Titled, partsOf } from './sections'
import { NotStarted, PageSessions, SessionsOff, useWhyOff } from './sessions'
import styles from './sheet.module.css'
import { KindIcon } from './side'
import { Talked, ToCome, namesOf } from './talks'
import { TasksUnder } from './tasks'
import { follow } from './to'
import { MeetingBand, TopicBox, Unplanned } from './topic'

export const LONG = 60
const ROWS = 8
const NEAR = 6
export const HISTORY = 'History'
export const PEOPLE = 'People'
export const MENTIONED = 'Mentioned in'
export const OTHERS = 'Other reviews'
export const EARLIER = 'Earlier meetings'

const FACTS: Record<
  FactOf,
  { icon?: ReactNode; tone?: string; label?: 'secondary' | 'attention' | 'danger' | 'done' }
> = {
  active: { icon: <PulseIcon className={styles.Good} /> },
  blocked: { icon: <BlockedIcon />, tone: styles.Bad },
  waiting: { icon: <IssueDraftIcon />, tone: styles.Muted },
  done: { icon: <CheckCircleIcon className={styles.Done} /> },
  aside: { icon: <ArchiveIcon />, tone: styles.Muted },
  due: { icon: <CalendarIcon />, tone: styles.Muted },
  late: { icon: <AlertIcon />, tone: styles.Bad },
  focus: { icon: <TelescopeIcon /> },
  reference: { icon: <FileIcon />, tone: styles.Muted },
  often: { icon: <IterationsIcon />, tone: styles.Muted },
  next: { icon: <CalendarIcon />, tone: styles.Muted },
  worked: { icon: <HistoryIcon />, tone: styles.Muted },
  open: { label: 'secondary' },
  finished: { label: 'done' },
  frozen: { icon: <CalendarIcon />, tone: styles.Muted },
  covers: { icon: <HistoryIcon />, tone: styles.Muted },
  about: { icon: <PersonIcon />, tone: styles.Muted },
  ahead: { label: 'secondary' },
  today: { label: 'attention' },
  past: { label: 'danger' },
  held: { label: 'done' },
  on: { icon: <CalendarIcon />, tone: styles.Muted },
}

function Fact({ of, said }: FactShown) {
  const { icon, tone = '', label } = FACTS[of]
  if (label)
    return (
      <span className={styles.Fact}>
        <Label variant={label}>
          <Pieces of={said} />
        </Label>
      </span>
    )
  return (
    <Text size="medium" className={`${styles.Fact} ${tone}`}>
      {icon}
      <span>
        <Pieces of={said} />
      </span>
    </Text>
  )
}

function Work({ rows, finished, name, id, isOverTasks }: WorkUnder & { id: string; isOverTasks: boolean }) {
  const [all, setAll] = useState(false)
  const { shown, ...more } = useCut(rows, ROWS, isMarkedItself)
  const isOpened = all || finished.some(isMarkedItself)
  return (
    <section className={styles.Section}>
      <Titled id={id} name={name}>
        <CounterLabel>{rows.filter(({ mark }) => mark?.how !== 'gone').length}</CounterLabel>
      </Titled>
      <ul aria-labelledby={id} className={styles.Rows}>
        {[...shown, ...(isOpened ? finished : [])].map(({ row, mark }) => (
          <li key={row.path} className={isOverTasks ? `${styles.Row} ${styles.OverTasks}` : styles.Row}>
            <Marked mark={mark} page={row.path ?? undefined}>
              <Row {...row} />
            </Marked>
          </li>
        ))}
      </ul>
      <More {...more} />
      {!isOpened && finished.length > 0 && (
        <Button variant="invisible" onClick={() => setAll(true)}>{`Show ${finished.length} finished`}</Button>
      )}
    </section>
  )
}

export const Beside = ({ id, name, children }: { id?: string; name: string; children: ReactNode }) => (
  <section>
    <Heading as="h2" variant="small" id={id} className={styles.Beside}>
      {name}
    </Heading>
    {children}
  </section>
)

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

function Earlier({ of }: { of: EarlierMeeting[] }) {
  const id = useId()
  const { shown, ...more } = useCut(of, NEAR, isMarkedItself)
  if (of.length === 0) return null
  return (
    <Beside id={id} name={EARLIER}>
      <ul aria-labelledby={id} className={styles.Near}>
        {shown.map(({ path, day, said, mark }) => (
          <li key={path}>
            <Marked mark={mark} page={path}>
              <div className={styles.Before}>
                <span className={styles.Icon}>
                  <KindIcon kind="meeting" />
                </span>
                <span className={styles.About}>
                  <Text size="medium">
                    <Link href={addressOf(path)} onClick={follow} className={styles.Whole}>
                      {day}
                    </Link>
                  </Text>
                  <Text size="small" className={styles.Muted}>
                    {said}
                  </Text>
                </span>
              </div>
            </Marked>
          </li>
        ))}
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

const STATUS: FactOf[] = ['active', 'blocked', 'waiting', 'done', 'aside']
const DATE: FactOf[] = ['due', 'late']
const FOCUS: FactOf[] = ['focus']

function changedBy(change: Changeable | null) {
  if (!isOpen(change)) return change ? STATUS : []
  return [...STATUS, ...DATE, ...(change.open.focus === null ? [] : FOCUS)]
}

interface ControlProps<Of extends Changeable> {
  change: Of
  held: FactShown[]
  as: (props: { change: Of; icon: ReactNode; tone?: string; children: ReactNode }) => ReactNode
  none: string
  noneOf: FactOf
}

function Control<Of extends Changeable>({ change, held, as: Changes, none, noneOf }: ControlProps<Of>) {
  const fact = held.find(({ mark }) => mark?.how !== 'gone')
  const gone = held.find(({ mark }) => mark?.how === 'gone')
  const { icon, tone } = FACTS[fact?.of ?? noneOf]
  return (
    <>
      <Marked mark={fact?.mark ?? null}>
        <Changes change={change} icon={icon} tone={tone}>
          {fact ? <Pieces of={fact.said} /> : none}
        </Changes>
      </Marked>
      {gone && <Marked mark={gone.mark} />}
    </>
  )
}

function Controls({ change, facts }: { change: Changeable; facts: FactShown[] }) {
  const held = (kinds: FactOf[]) => facts.filter(({ of }) => kinds.includes(of))
  return (
    <>
      <Control change={change} held={held(STATUS)} as={StatusFact} none="" noneOf="waiting" />
      {isOpen(change) && <Control change={change} held={held(DATE)} as={DateFact} none="Give it a date" noneOf="due" />}
      {isOpen(change) && change.open.focus !== null && (
        <Control change={change} held={held(FOCUS)} as={FocusFact} none="Put in focus" noneOf="focus" />
      )}
    </>
  )
}

function OtherReviews({ of }: { of: Neighbour[] }) {
  const id = useId()
  return (
    <Beside id={id} name={OTHERS}>
      <Others of={of} named={id} />
    </Beside>
  )
}

export const Above = ({ pages }: { pages: PageNamed[] }) =>
  pages.length > 0 && (
    <Breadcrumbs>
      {pages.map(({ path, title }) => (
        <Breadcrumbs.Item key={path} href={addressOf(path)} onClick={follow} className={styles.Crumb}>
          {title}
        </Breadcrumbs.Item>
      ))}
    </Breadcrumbs>
  )

function Header({ address, title, retitled, sheet }: SheetPageProps) {
  const { above, change, facts, kind, meeting, named, review } = sheet
  const others = facts.filter(({ of }) => !changedBy(change).includes(of))
  const keys = keysOf(others)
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
      {(facts.length > 0 || change !== null) && (
        <div className={styles.Facts}>
          {change && <Controls change={change} facts={facts} />}
          {others.map((fact, at) => (
            <Marked mark={fact.mark} key={keys[at]}>
              {fact.mark?.how !== 'gone' && <Fact {...fact} />}
            </Marked>
          ))}
        </div>
      )}
    </header>
  )
}

const topicsOf = ({ path, counted, ticks, adds }: MeetingShown, address: string): Around => ({
  beside: counted !== null && <CounterLabel>{counted}</CounterLabel>,
  after: adds && <TopicBox adds={adds} address={address} />,
  ticks: ticks ? path : undefined,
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

export function Laid({ pane, beside, children }: { pane: ReactNode; beside: string; children: ReactNode }) {
  const isNarrowed = useSyncExternalStore(onSessions, sessionsSeen).shown !== null
  return (
    <div className={styles.Laid}>
      <PageLayout containerWidth="full" padding="none" columnGap="normal" rowGap="normal">
        <PageLayout.Content as="div" padding="none">
          <div className={`${styles.Sheet} ${pane ? '' : styles.Alone}`}>{children}</div>
          {isNarrowed && pane && <div className={styles.Laid}>{pane}</div>}
        </PageLayout.Content>
        {!isNarrowed && pane && (
          <PageLayout.Pane aria-label={beside} divider="none" padding="none">
            {pane}
          </PageLayout.Pane>
        )}
      </PageLayout>
    </div>
  )
}

export interface SheetPageProps extends Pick<PageShown, 'title' | 'retitled'> {
  address: string
  sheet: Sheet
}

export function SheetPage(props: SheetPageProps) {
  const { address, title, sheet } = props
  const { body, change, history, meeting, next, review, saved, summary, talking, tasks, to_come } = sheet
  const { unplanned, work } = sheet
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
    if (meeting && head === at(meeting.decided)) return decidedAt(meeting, title)
    return {}
  }
  return (
    <Stack as="main" gap="none" padding={EDGE} className={styles.Page}>
      <Header {...props} />
      <Bar stops={stops} />
      <Laid pane={pane} beside="Beside the page">
        {next && (
          <Lead
            label={next.is_set ? 'Next step' : null}
            isOneLine={!next.is_set && next.mark === null}
            action={isOpen(change) && <StepButton change={change} />}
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
            {talking && <Talked {...talking} ids={ids.slice(under, stands)} />}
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
