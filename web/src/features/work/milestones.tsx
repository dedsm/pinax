import { type KeyboardEvent, useRef, useState } from 'react'
import type { MilestoneShown } from '../../generated'
import { Refused, onALine } from '../../shared/saving/asked'
import asked from '../../shared/saving/asked.module.css'
import { leave, placeOf } from '../../shared/saving/saving'
import { isPressed } from '../../shared/shortcuts'
import type { Milestones } from '../../shared/text/cut'
import { Button, CalendarIcon, CheckIcon, Dialog, FormControl, PlusIcon, TextInput } from '../../ui'
import { addMilestone, askForAMilestone, askForItsDay, dateMilestone, reach, reopen } from './changes'
import { DayField, useDay } from './dated'
import styles from './work.module.css'

const ADD_A_MILESTONE = 'Add a milestone'
const BY_WHICH_DAY = 'By which day'
const NO_DAY = 'Say by which day.'
const NOT_CHANGED = 'Nothing was changed'

const REACHED = 'Reached'
const REOPEN = 'Reopen'

const placeOfOne = (path: string, { nth }: MilestoneShown) => placeOf(path, `milestone-${nth}`)

const placeOfItsDay = (path: string, { nth }: MilestoneShown) => placeOf(path, `milestone-day-${nth}`)

export const milestonesOf = (path: string): Milestones => ({
  day: (of, said) => {
    if (of.reached) return null
    const place = placeOfItsDay(path, of)
    const day = said ?? 'No day'
    return (
      <Button
        variant="invisible"
        leadingVisual={CalendarIcon}
        aria-label={`${day}: ${of.text}`}
        data-changes={place}
        onClick={() => askForItsDay(place, path, of)}
      >
        {day}
      </Button>
    )
  },
  settle: (of) => {
    const place = placeOfOne(path, of)
    return of.reached ? (
      <Button
        variant="invisible"
        size="small"
        aria-label={`${REOPEN}: ${of.text}`}
        data-changes={place}
        onClick={() => reopen(place, path, of)}
      >
        {REOPEN}
      </Button>
    ) : (
      <Button
        size="small"
        leadingVisual={CheckIcon}
        aria-label={`${REACHED}: ${of.text}`}
        data-changes={place}
        onClick={() => reach(place, path, of)}
      >
        {REACHED}
      </Button>
    )
  },
})

export function MilestoneButton({ path }: { path: string }) {
  const place = placeOf(path, 'milestone')
  return (
    <Button
      variant="invisible"
      leadingVisual={PlusIcon}
      className={styles.Adds}
      data-changes={place}
      onClick={() => askForAMilestone(place, path)}
    >
      {ADD_A_MILESTONE}
    </Button>
  )
}

const keeping = (save: () => void) => (event: KeyboardEvent) => {
  if (!isPressed('keepTheLine', event.nativeEvent)) return
  event.preventDefault()
  save()
}

export function MilestoneDialog() {
  const [text, setText] = useState('')
  const [isUnsaid, setUnsaid] = useState(false)
  const day = useDay('')
  const field = useRef<HTMLInputElement>(null)
  const save = () => {
    const isEmpty = text.trim() === ''
    setUnsaid(isEmpty)
    if (day.isSaid() && !isEmpty) addMilestone(text.trim(), day.value)
  }
  const pressed = keeping(save)
  return (
    <Dialog
      title={ADD_A_MILESTONE}
      width="large"
      initialFocusRef={field}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        { content: 'Add it', buttonType: 'primary', onClick: save },
      ]}
    >
      <div className={asked.Form}>
        <FormControl>
          <FormControl.Label>What is reached</FormControl.Label>
          <TextInput
            ref={field}
            block
            value={text}
            onChange={(event) => {
              setText(onALine(event.target.value))
              setUnsaid(false)
            }}
            onKeyDown={pressed}
          />
          {isUnsaid && <FormControl.Validation variant="error">Say what is reached.</FormControl.Validation>}
        </FormControl>
        <DayField of={day} label={BY_WHICH_DAY} missing={NO_DAY} isShort pressed={pressed} />
      </div>
      <Refused title={NOT_CHANGED} />
    </Dialog>
  )
}

export function MilestoneDayDialog({ milestone }: { milestone: MilestoneShown }) {
  const day = useDay(milestone.on ?? '')
  const save = () => {
    if (day.isSaid()) dateMilestone(day.value)
  }
  return (
    <Dialog
      title={milestone.text}
      width="large"
      initialFocusRef={day.field}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        { content: 'Save', buttonType: 'primary', onClick: save },
      ]}
    >
      <DayField of={day} label={BY_WHICH_DAY} missing={NO_DAY} isShort pressed={keeping(save)} />
      <Refused title={NOT_CHANGED} />
    </Dialog>
  )
}
