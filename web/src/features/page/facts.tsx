import type { ReactNode } from 'react'
import type { Changeable, FactOf, FactShown } from '../../generated'
import { keysOf } from '../../shared/keys'
import styles from '../../shared/sheet/sheet.module.css'
import { Marked } from '../../shared/text/mark'
import { Pieces } from '../../shared/text/pieces'
import {
  AlertIcon,
  ArchiveIcon,
  BlockedIcon,
  CalendarIcon,
  CheckCircleIcon,
  FileIcon,
  HistoryIcon,
  IssueDraftIcon,
  IterationsIcon,
  Label,
  PersonIcon,
  PulseIcon,
  TelescopeIcon,
  Text,
} from '../../ui'
import { DateFact, FocusFact, StatusFact, isOpen } from '../work'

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

export function Facts({ change, facts }: { change: Changeable | null; facts: FactShown[] }) {
  const others = facts.filter(({ of }) => !changedBy(change).includes(of))
  const keys = keysOf(others)
  if (facts.length === 0 && change === null) return null
  return (
    <div className={styles.Facts}>
      {change && <Controls change={change} facts={facts} />}
      {others.map((fact, at) => (
        <Marked mark={fact.mark} key={keys[at]}>
          {fact.mark?.how !== 'gone' && <Fact {...fact} />}
        </Marked>
      ))}
    </div>
  )
}
