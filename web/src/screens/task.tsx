import { Fragment, type ReactNode, useId } from 'react'
import { pathAt } from '../address'
import { type TaskHere, askForItsDate, askWhatItIsUnder, finishHere, openAgain, placeOf } from '../changing'
import type { OtherTasks, PageNamed, TaskScreen as TaskShown } from '../generated'
import { addressOf } from '../opening'
import {
  AlertIcon,
  Button,
  CalendarIcon,
  CheckIcon,
  Heading,
  HistoryIcon,
  Link,
  LinkIcon,
  PersonIcon,
  Stack,
  Text,
} from '../ui'
import { FactButton } from './change'
import { EDGE } from './edge'
import { Pieces, designed } from './pieces'
import { Titled } from './sections'
import { NotStarted, PageSessions, SessionsOff, useWhyOff } from './sessions'
import { Above, Beside, LONG, Laid } from './sheet'
import styles from './sheet.module.css'
import { KindIcon } from './side'
import { To, follow } from './to'

export const underPlace = (path: string) => placeOf(path, 'under')

export const datePlace = (path: string) => placeOf(path, 'date')

const Fact = ({ icon, tone, children }: { icon: ReactNode; tone?: string; children: ReactNode }) => (
  <Text size="medium" className={`${styles.Fact} ${tone ?? styles.Muted}`}>
    {icon}
    <span>{children}</span>
  </Text>
)

const Detail = ({ name, children }: { name: string; children: ReactNode }) => (
  <>
    <dt className={styles.Muted}>
      <Text size="medium">{name}</Text>
    </dt>
    <dd className={styles.Value}>
      <Text size="medium" className={styles.Line}>
        {children}
      </Text>
    </dd>
  </>
)

const Leads = ({ name, to }: { name: string; to: PageNamed | null }) =>
  to && (
    <Detail name={name}>
      <To path={to.path}>{to.title}</To>
    </Detail>
  )

function Also({ name, rows }: OtherTasks) {
  const id = useId()
  return (
    <Beside id={id} name={name}>
      <ul aria-labelledby={id} className={styles.Near}>
        {rows.map(({ path, title, said }) => (
          <li key={path}>
            <Link href={addressOf(path)} onClick={follow} className={styles.Neighbour}>
              <span className={styles.Icon}>
                <KindIcon kind="task" />
              </span>
              <span className={styles.About}>
                <Text size="medium" className={styles.Line}>
                  {title}
                </Text>{' '}
                <Text size="small" className={`${styles.Line} ${styles.Muted}`}>
                  {said}
                </Text>
              </span>
            </Link>
          </li>
        ))}
      </ul>
    </Beside>
  )
}

type Shown = TaskShown & { here: TaskHere }

function Facts({ here, with: held, at, due, change, unfiled }: Shown) {
  const isLate = at?.presses === 'late'
  return (
    <div className={styles.Facts}>
      {held && (
        <Fact icon={<PersonIcon />}>
          {held.says}{' '}
          {held.people.map(({ path, title }, nth) => (
            <Fragment key={path}>
              {nth > 0 && ', '}
              <To path={path} inline>
                {title}
              </To>
            </Fragment>
          ))}
        </Fact>
      )}
      {at && (
        <Fact icon={isLate ? <AlertIcon /> : <HistoryIcon />} tone={isLate ? styles.Bad : undefined}>
          {at.said}
        </Fact>
      )}
      {change && (
        <FactButton
          place={datePlace(here.path)}
          icon={<CalendarIcon />}
          tone={styles.Muted}
          press={(place) => askForItsDate(place, here, change)}
        >
          {due ?? 'Give it a date'}
        </FactButton>
      )}
      {!change && due !== null && <Fact icon={<CalendarIcon />}>{due}</Fact>}
      {unfiled && (
        <FactButton
          place={underPlace(here.path)}
          icon={<LinkIcon />}
          tone={styles.Muted}
          press={(place) => askWhatItIsUnder(place, here)}
        >
          Put it under a page
        </FactButton>
      )}
    </div>
  )
}

function Settling({ here, settles }: Shown) {
  const place = placeOf(here.path, settles ? 'finish' : 'open')
  return settles ? (
    <Button
      data-changes={place}
      variant="primary"
      leadingVisual={CheckIcon}
      onClick={({ detail }) => detail <= 1 && finishHere(place, here)}
    >
      {settles.name}
    </Button>
  ) : (
    <Button data-changes={place} onClick={() => openAgain(place, here)}>
      Open it again
    </Button>
  )
}

export function TaskScreen({ address, ...task }: TaskShown & { address: string }) {
  const { id, title, above, settles, notes, added, from, under, also } = task
  const shown = { ...task, here: { id, title, path: pathAt(address) } }
  const named = useId()
  const off = useWhyOff()
  const pane = (
    <div className={styles.Pane}>
      <Beside name="Details">
        <dl className={styles.Fields}>
          {added !== null && <Detail name="Added">{added}</Detail>}
          <Leads name="From" to={from} />
          <Leads name="For" to={under} />
        </dl>
      </Beside>
      {also && <Also {...also} />}
      {off !== null && <SessionsOff why={off} />}
    </div>
  )
  return (
    <Stack as="main" gap="none" padding={EDGE} className={styles.Page}>
      <header>
        <Above pages={above} />
        <div className={styles.Named}>
          <span className={styles.Tile}>
            <KindIcon kind="task" size={24} aria-label="Task" />
          </span>
          <div className={styles.Title}>
            <Heading as="h1" className={title.length > LONG ? styles.Long : undefined}>
              {title}
            </Heading>
          </div>
          <div className={styles.Session}>
            <Settling {...shown} key={settles?.name} />
            <PageSessions address={address} isFinished={settles === null} />
          </div>
        </div>
        <NotStarted address={address} />
        <Facts {...shown} />
      </header>
      <Laid pane={pane} beside="Beside the task">
        <div className={`${styles.Text} ${designed}`}>
          <section>
            <Titled id={named} name="Notes" />
            {notes.length > 0 ? (
              <Pieces of={notes} />
            ) : (
              <Text as="p" size="medium" className={styles.Unsaid}>
                Nothing is noted yet.
              </Text>
            )}
          </section>
        </div>
      </Laid>
    </Stack>
  )
}
