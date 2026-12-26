import {
  Fragment,
  type KeyboardEvent,
  type ReactNode,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react'
import {
  type Line,
  type Open,
  askFor,
  change as make,
  changingSeen,
  dismiss,
  finish,
  isAsked,
  isOpen,
  isStill,
  leave,
  moveTo,
  onChanging,
  placeOf,
  returnToPlace,
  stepTo,
  undo,
} from '../changing'
import type { Changeable } from '../generated'
import { INBOX } from '../address'
import { addressNow, addressOf, go } from '../opening'
import { isTyped } from '../typed'
import {
  ActionList,
  ActionMenu,
  ArchiveIcon,
  ArrowRightIcon,
  Banner,
  Button,
  CalendarIcon,
  CheckCircleIcon,
  CheckIcon,
  Dialog,
  FormControl,
  IconButton,
  KebabHorizontalIcon,
  BlockedIcon,
  TelescopeIcon,
  Text,
  TextInput,
} from '../ui'
import styles from './change.module.css'
import { onALine } from './asked'
import { CaptureDialog } from './capture'
import { ClosingDialog, LAST_DAY } from './closing'
import { DecisionDialog } from './decision'
import { ProjectDialog } from './project'
import { Words } from './said'

interface ItemProps {
  icon: ReactNode
  choose: () => void
  children: ReactNode
}

const Item = ({ icon, choose, children }: ItemProps) => (
  <ActionList.Item onSelect={choose}>
    <ActionList.LeadingVisual>{icon}</ActionList.LeadingVisual>
    {children}
  </ActionList.Item>
)

function Menu({ change, titled }: { change: Open; titled: string }) {
  const { path, open } = change
  const { standing, step, due, focus, quiet } = open
  const says = useId()
  const place = placeOf(path, 'row')
  const isBlocked = standing === 'blocked'
  return (
    <>
      <span id={says} hidden>
        Change
      </span>
      <ActionMenu>
        <ActionMenu.Anchor>
          <IconButton
            data-changes={place}
            aria-labelledby={`${says} ${titled}`}
            icon={KebabHorizontalIcon}
            size="small"
            variant="invisible"
          />
        </ActionMenu.Anchor>
        <ActionMenu.Overlay align="end">
          <ActionList>
            <Item
              icon={step === null ? <ArrowRightIcon /> : <CheckCircleIcon />}
              choose={() => askFor('step', place, change)}
            >
              {step === null ? 'Set the next step…' : 'Step done, what next…'}
            </Item>
            <Item icon={<CalendarIcon />} choose={() => askFor('date', place, change)}>
              {due === null ? 'Give it a date…' : 'Move the date…'}
            </Item>
            {focus !== null && (
              <Item icon={<TelescopeIcon />} choose={() => make(place, path, { focus: { was: focus, to: !focus } })}>
                {focus ? 'Take out of focus' : 'Put in focus'}
              </Item>
            )}
            <Item
              icon={<BlockedIcon />}
              choose={() => make(place, path, { standing: { was: standing, to: isBlocked ? 'active' : 'blocked' } })}
            >
              {isBlocked ? 'Not blocked any more' : 'It is blocked'}
            </Item>
            <ActionList.Divider />
            <Item icon={<CheckIcon />} choose={() => make(place, path, { finish: { was: standing, step: null } })}>
              All of it is done
            </Item>
            {quiet && (
              <Item icon={<ArchiveIcon />} choose={() => make(place, path, { aside: { was: standing } })}>
                Set aside
              </Item>
            )}
          </ActionList>
        </ActionMenu.Overlay>
      </ActionMenu>
    </>
  )
}

export const RowMenu = ({ change, titled }: { change: Changeable | null; titled: string }) => (
  <div className={styles.Place}>{isOpen(change) && <Menu change={change} titled={titled} />}</div>
)

interface FactProps<Of = Open> {
  change: Of
  icon: ReactNode
  tone?: string
  children: ReactNode
}

export const StatusFact = ({ change: { path, statuses }, icon, tone, children }: FactProps<Changeable>) => (
  <ActionMenu>
    <ActionMenu.Button
      data-changes={placeOf(path, 'status')}
      size="small"
      leadingVisual={<span className={tone}>{icon}</span>}
    >
      {children}
    </ActionMenu.Button>
    <ActionMenu.Overlay>
      <ActionList selectionVariant="single">
        {statuses.map(({ name, held, wanted }) => (
          <Fragment key={name}>
            {'finish' in wanted && <ActionList.Divider />}
            <ActionList.Item selected={held} onSelect={() => make(placeOf(path, 'status'), path, wanted)}>
              {name}
            </ActionList.Item>
          </Fragment>
        ))}
      </ActionList>
    </ActionMenu.Overlay>
  </ActionMenu>
)

export const DateFact = ({ change, icon, tone, children }: FactProps) => (
  <Button
    data-changes={placeOf(change.path, 'date')}
    size="small"
    variant="invisible"
    className={styles.Fact}
    leadingVisual={<span className={tone}>{icon}</span>}
    onClick={() => askFor('date', placeOf(change.path, 'date'), change)}
  >
    <Text size="medium" weight="normal" className={tone}>
      {children}
    </Text>
  </Button>
)

export const FocusFact = ({
  change: {
    path,
    open: { focus },
  },
  icon,
  tone,
  children,
}: FactProps) => (
  <Button
    data-changes={placeOf(path, 'focus')}
    size="small"
    variant="invisible"
    className={styles.Fact}
    leadingVisual={<span className={tone}>{icon}</span>}
    onClick={() => focus !== null && make(placeOf(path, 'focus'), path, { focus: { was: focus, to: !focus } })}
  >
    <Text size="medium" weight="normal" className={tone}>
      {children}
    </Text>
  </Button>
)

export function StepButton({ change }: { change: Open }) {
  const isSet = change.open.step !== null
  const place = placeOf(change.path, 'step')
  return (
    <Button
      data-changes={place}
      leadingVisual={isSet ? CheckIcon : undefined}
      onClick={() => askFor('step', place, change)}
    >
      {isSet ? 'Step done' : 'Set the next step'}
    </Button>
  )
}

function StepDialog({ change: { title, open } }: { change: Open }) {
  const [next, setNext] = useState('')
  const field = useRef<HTMLInputElement>(null)
  const isSet = open.step !== null
  const step = next.trim() || null
  const isNothing = !isSet && step === null
  const pressed = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' || event.nativeEvent.isComposing) return
    event.preventDefault()
    if (!isNothing) stepTo(step)
  }
  return (
    <Dialog
      title={isSet ? 'Step done' : 'Set the next step'}
      subtitle={title}
      width="large"
      initialFocusRef={field}
      onClose={leave}
      footerButtons={[
        { content: isSet ? 'That was all of it: finish' : 'All of it is done', onClick: finish },
        { content: 'Save', buttonType: 'primary', disabled: isNothing, onClick: () => stepTo(step) },
      ]}
    >
      {isSet && (
        <Text as="p" className={styles.Struck}>
          <s>{open.step}</s>
        </Text>
      )}
      <FormControl>
        <FormControl.Label>What comes next?</FormControl.Label>
        <TextInput
          ref={field}
          block
          value={next}
          onChange={(event) => setNext(onALine(event.target.value))}
          onKeyDown={pressed}
        />
        {isSet && (
          <FormControl.Caption>
            The step you did goes to the history. Leave this empty if you do not know yet.
          </FormControl.Caption>
        )}
      </FormControl>
    </Dialog>
  )
}

function DateDialog({
  change: {
    title,
    open: { due, said, days },
  },
}: {
  change: Open
}) {
  const [day, setDay] = useState(due ?? '')
  const [isHalfWritten, setHalfWritten] = useState(false)
  const [isUnfinished, setUnfinished] = useState(false)
  const field = useRef<HTMLInputElement>(null)
  const save = () => {
    if (field.current?.validity.valid) moveTo(day || null)
    else setUnfinished(true)
  }
  const pressed = (event: KeyboardEvent) => {
    if (event.key !== 'Enter') return
    event.preventDefault()
    save()
  }
  return (
    <Dialog
      title={due === null ? 'Give it a date' : 'Move the date'}
      subtitle={title}
      width="large"
      initialFocusRef={field}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        { content: 'Save', buttonType: 'primary', disabled: day === (due ?? '') && !isHalfWritten, onClick: save },
      ]}
    >
      <ActionList variant="full" className={styles.Days}>
        {days.map(({ name, said, on }) => (
          <ActionList.Item key={on} onSelect={() => moveTo(on)}>
            {name}
            <ActionList.TrailingVisual>{` ${said}`}</ActionList.TrailingVisual>
          </ActionList.Item>
        ))}
      </ActionList>
      <FormControl>
        <FormControl.Label>Another day</FormControl.Label>
        <TextInput
          ref={field}
          block
          type="date"
          max={LAST_DAY}
          value={day}
          onChange={(event) => {
            setDay(event.target.value)
            setUnfinished(false)
          }}
          onKeyDown={pressed}
          onKeyUp={() => setHalfWritten(field.current?.validity.badInput ?? false)}
        />
        {isUnfinished && (
          <FormControl.Validation variant="error">Write the day, the month and the year.</FormControl.Validation>
        )}
        <FormControl.Caption>
          {due === null ? 'It has no date.' : `${said} Empty takes the date away.`}
        </FormControl.Caption>
      </FormControl>
    </Dialog>
  )
}

export function ChangeDialog({ shuts }: { shuts: number }) {
  const { asked } = useSyncExternalStore(onChanging, changingSeen)
  useLayoutEffect(returnToPlace, [asked])
  if (!isAsked(asked, shuts)) return null
  if (asked.of === 'capture') return <CaptureDialog {...asked} now={shuts} />
  if (asked.of === 'project') return <ProjectDialog note={asked.note} />
  if (asked.of === 'decision') return <DecisionDialog title={asked.title} />
  if (asked.of === 'closing') return <ClosingDialog title={asked.title} closes={asked.closes} />
  const Asks = asked.of === 'step' ? StepDialog : DateDialog
  return <Asks change={asked.change} />
}

function Said({ line }: { line: Line }) {
  const { made, task, title, said, inInbox, undo: id } = line
  return (
    <Banner
      variant={made ? 'success' : 'critical'}
      layout="compact"
      actionsLayout="inline"
      title={title ?? undefined}
      description={made ? undefined : <Words text={said} />}
      primaryAction={id !== null && <Banner.PrimaryAction onClick={undo}>Undo</Banner.PrimaryAction>}
      secondaryAction={
        inInbox &&
        addressNow() !== INBOX && (
          <Banner.SecondaryAction onClick={() => go(INBOX)}>Show the Inbox</Banner.SecondaryAction>
        )
      }
      onDismiss={dismiss}
    >
      {made && (
        <Banner.Title>
          <span className={styles.Says}>{task === null ? <Words text={said} /> : said}</span>
        </Banner.Title>
      )}
    </Banner>
  )
}

function onKeyToUndo(event: globalThis.KeyboardEvent) {
  const { key, ctrlKey, metaKey, altKey, shiftKey } = event
  if (key.toLowerCase() !== 'z' || !(ctrlKey || metaKey) || altKey || shiftKey || isTyped(event)) return
  event.preventDefault()
  undo()
}

export function ChangeLine({ opened, shuts }: { opened: number; shuts: number }) {
  const { line, saving: isWaiting, asked, settled } = useSyncExternalStore(onChanging, changingSeen)
  useEffect(() => {
    document.addEventListener('keydown', onKeyToUndo)
    return () => document.removeEventListener('keydown', onKeyToUndo)
  }, [])
  useLayoutEffect(returnToPlace, [line, settled])
  const saving = isWaiting && !isAsked(asked, shuts)
  const isBeside = line !== null && line.notes !== null && addressNow() === addressOf(line.notes)
  const isShown = line !== null && !isBeside && isStill(line, { opened, shuts })
  return (
    <div aria-live="polite" className={saving || isShown ? styles.Foot : undefined}>
      {(saving || isShown) && (
        <div className={styles.Line} data-line>
          {saving ? <Banner layout="compact" title="Saving…" /> : line && <Said line={line} />}
        </div>
      )}
    </div>
  )
}
