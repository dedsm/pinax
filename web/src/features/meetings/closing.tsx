import { type KeyboardEvent, type ReactNode, type RefObject, useRef, useState } from 'react'
import type { ClosingShown, MeetsNext, Piece } from '../../generated'
import { keysOf } from '../../shared/keys'
import { Refused } from '../../shared/saving/asked'
import { leave, placeOf } from '../../shared/saving/saving'
import { isPressed } from '../../shared/shortcuts'
import { textOf } from '../../shared/text/pieces'
import { Button, Dialog, FormControl, Text, TextInput } from '../../ui'
import { LAST_DAY } from '../work'
import { askToClose, close, leaveNotes } from './changes'
import styles from './closing.module.css'

const CLOSE = 'close'

export const isToClose = (at: EventTarget | null) =>
  at instanceof HTMLElement && (at.dataset.changes?.startsWith(placeOf('', CLOSE)) ?? false)

interface CloseProps {
  path: string
  title: string
  closes: ClosingShown
}

export function CloseButton({ path, title, closes }: CloseProps) {
  const place = placeOf(path, CLOSE)
  return (
    <Button
      variant="primary"
      data-changes={place}
      onClick={() => askToClose(place, path, title, closes)}
      onBlur={() => leaveNotes(path)}
    >
      Close the meeting
    </Button>
  )
}

const Along = ({ of }: { of: Piece[][] }) => {
  const keys = keysOf(of)
  return (
    <ul className={styles.Along}>
      {of.map((topic, at) => (
        <li key={keys[at]}>{textOf(topic)}</li>
      ))}
    </ul>
  )
}

interface AsksProps extends Pick<ClosingShown, 'talked' | 'along'> {
  title: string
  says: string
  what: string
  field?: ReactNode
  first?: RefObject<HTMLInputElement | null>
  save: () => void
}

function Asks({ title, talked, along, says, what, field, first, save }: AsksProps) {
  const isAny = along.length > 0
  const said = isAny ? `${says}${what}` : says && `${says}.`
  return (
    <Dialog
      title="Close this meeting"
      subtitle={title}
      width="large"
      initialFocusRef={first}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        { content: 'Close it', buttonType: 'primary', onClick: save },
      ]}
    >
      <div className={styles.Form}>
        <Text as="p" className={styles.Said}>
          {talked} {!field && said}
        </Text>
        {field}
        {field && said && (
          <Text as="p" className={styles.Said}>
            {said}
          </Text>
        )}
        {isAny && <Along of={along} />}
      </div>
      <Refused title="Nothing was changed" />
    </Dialog>
  )
}

type ChosenProps = Pick<CloseProps, 'title' | 'closes'> & Extract<MeetsNext, { chosen: unknown }>['chosen']

function Chosen({ title, closes, on, from, said }: ChosenProps) {
  const [day, setDay] = useState(on ?? '')
  const [wrong, setWrong] = useState<string | null>(null)
  const field = useRef<HTMLInputElement>(null)
  const save = () => {
    const { valid, badInput } = field.current?.validity ?? { valid: true, badInput: false }
    if (valid) close(day || null)
    else setWrong(badInput ? 'Write the day, the month and the year.' : 'Choose a day after today.')
  }
  const pressed = (event: KeyboardEvent) => {
    if (!isPressed('keepTheLine', event.nativeEvent)) return
    event.preventDefault()
    save()
  }
  const asks = (
    <FormControl>
      <FormControl.Label>You meet again on</FormControl.Label>
      <TextInput
        ref={field}
        block
        type="date"
        min={from}
        max={LAST_DAY}
        value={day}
        onChange={(event) => {
          setDay(event.target.value)
          setWrong(null)
        }}
        onKeyDown={pressed}
      />
      <FormControl.Caption>{said}</FormControl.Caption>
      {wrong !== null && <FormControl.Validation variant="error">{wrong}</FormControl.Validation>}
    </FormControl>
  )
  return (
    <Asks
      {...closes}
      title={title}
      field={asks}
      first={field}
      says={day ? '' : 'With no date no page is made for the next meeting yet'}
      what={day ? 'These come along:' : ', and these stay open:'}
      save={save}
    />
  )
}

export function ClosingDialog({ title, closes }: Pick<CloseProps, 'title' | 'closes'>) {
  const { next } = closes
  if (next === 'over')
    return (
      <Asks
        {...closes}
        title={title}
        says="These meetings have ended, so no page is made"
        what=", and these stay open:"
        save={() => close(null)}
      />
    )
  if ('planned' in next)
    return (
      <Asks
        {...closes}
        title={title}
        says={next.planned.said}
        what=", and these come along:"
        save={() => close(next.planned.on)}
      />
    )
  return <Chosen {...next.chosen} title={title} closes={closes} />
}
