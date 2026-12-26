import { Fragment, type ReactNode, useId } from 'react'
import type { Changeable } from '../../generated'
import { placeOf } from '../../shared/saving/saving'
import {
  ActionList,
  ActionMenu,
  ArchiveIcon,
  ArrowRightIcon,
  BlockedIcon,
  Button,
  CalendarIcon,
  CheckCircleIcon,
  CheckIcon,
  IconButton,
  KebabHorizontalIcon,
  TelescopeIcon,
  Text,
} from '../../ui'
import { type Open, askFor, change as make, isOpen } from './changes'
import styles from './work.module.css'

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
  const { standing, step, stays, due, focus, quiet } = open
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
            {!stays && (
              <Item
                icon={step === null ? <ArrowRightIcon /> : <CheckCircleIcon />}
                choose={() => askFor('step', place, change)}
              >
                {step === null ? 'Set the next step…' : 'Step done, what next…'}
              </Item>
            )}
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

interface FactButtonProps {
  place: string
  icon: ReactNode
  tone?: string
  press: (place: string) => void
  children: ReactNode
}

export const FactButton = ({ place, icon, tone, press, children }: FactButtonProps) => (
  <Button
    data-changes={place}
    size="small"
    variant="invisible"
    className={styles.Fact}
    leadingVisual={<span className={tone}>{icon}</span>}
    onClick={() => press(place)}
  >
    <Text size="medium" weight="normal" className={tone}>
      {children}
    </Text>
  </Button>
)

export const DateFact = ({ change, ...shown }: FactProps) => (
  <FactButton {...shown} place={placeOf(change.path, 'date')} press={(place) => askFor('date', place, change)} />
)

export function FocusFact({ change: { path, open }, ...shown }: FactProps) {
  const { focus } = open
  const press = (place: string) => focus !== null && make(place, path, { focus: { was: focus, to: !focus } })
  return <FactButton {...shown} place={placeOf(path, 'focus')} press={press} />
}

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
