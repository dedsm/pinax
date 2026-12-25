import {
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
  askForADate,
  change as make,
  changingSeen,
  dismiss,
  isStill,
  leaveTheDate,
  moveTo,
  onChanging,
  placeOf,
  returnToPlace,
  undo,
} from '../changing'
import type { Changeable } from '../generated'
import { isTyped } from '../typed'
import {
  ActionList,
  ActionMenu,
  Banner,
  Button,
  CalendarIcon,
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
import { Words } from './said'

const LAST_DAY = '9999-12-31'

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

function Menu({ change, titled }: { change: Changeable; titled: string }) {
  const { path, standing, due, focus } = change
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
            <Item icon={<CalendarIcon />} choose={() => askForADate(place, change)}>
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
          </ActionList>
        </ActionMenu.Overlay>
      </ActionMenu>
    </>
  )
}

export const RowMenu = ({ change, titled }: { change: Changeable | null; titled: string }) => (
  <div className={styles.Place}>{change && <Menu change={change} titled={titled} />}</div>
)

interface FactProps {
  change: Changeable
  icon: ReactNode
  tone?: string
  children: ReactNode
}

export const StatusFact = ({ change: { path, standing, standings }, icon, tone, children }: FactProps) => (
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
        {standings.map(({ to, name }) => (
          <ActionList.Item
            key={to}
            selected={to === standing}
            onSelect={() => make(placeOf(path, 'status'), path, { standing: { was: standing, to } })}
          >
            {name}
          </ActionList.Item>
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
    onClick={() => askForADate(placeOf(change.path, 'date'), change)}
  >
    <Text size="medium" weight="normal" className={tone}>
      {children}
    </Text>
  </Button>
)

export const FocusFact = ({ change: { path, focus }, icon, tone, children }: FactProps) => (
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

function DateDialog({ change: { title, due, said, days } }: { change: Changeable }) {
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
      onClose={leaveTheDate}
      footerButtons={[
        { content: 'Cancel', onClick: leaveTheDate },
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
  return asked && asked.shuts === shuts && <DateDialog change={asked.change} />
}

function Said({ line: { made, said, undo: id } }: { line: Line }) {
  return (
    <Banner
      variant={made ? 'success' : 'critical'}
      layout="compact"
      actionsLayout="inline"
      title={made ? undefined : 'Nothing was changed'}
      description={made ? undefined : <Words text={said} />}
      primaryAction={id !== null && <Banner.PrimaryAction onClick={undo}>Undo</Banner.PrimaryAction>}
      onDismiss={dismiss}
    >
      {made && (
        <Banner.Title>
          <Words text={said} />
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
  const { line, saving } = useSyncExternalStore(onChanging, changingSeen)
  useEffect(() => {
    document.addEventListener('keydown', onKeyToUndo)
    return () => document.removeEventListener('keydown', onKeyToUndo)
  }, [])
  useLayoutEffect(returnToPlace, [line])
  const isShown = line !== null && isStill(line, { opened, shuts })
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
