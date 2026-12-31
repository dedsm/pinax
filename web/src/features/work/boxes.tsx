import { type KeyboardEvent, useRef, useState } from 'react'
import type { OpenWork } from '../../generated'
import { onALine } from '../../shared/saving/asked'
import { leave } from '../../shared/saving/saving'
import { isPressed } from '../../shared/shortcuts'
import { ActionList, Dialog, FormControl, Text, TextInput } from '../../ui'
import { type Open, finish, moveTo, stepTo } from './changes'
import { DayField, useDay } from './dated'
import { MilestoneDayDialog, MilestoneDialog } from './milestones'
import styles from './work.module.css'

function StepDialog({ change: { title, open } }: { change: Open }) {
  const [next, setNext] = useState('')
  const field = useRef<HTMLInputElement>(null)
  const isSet = open.step !== null
  const step = next.trim() || null
  const isNothing = !isSet && step === null
  const pressed = (event: KeyboardEvent) => {
    if (!isPressed('keepTheLine', event.nativeEvent)) return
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

interface DateDialogProps extends Pick<OpenWork, 'due' | 'said' | 'days'> {
  title: string
  save: (day: string | null) => void
}

export function DateDialog({ title, due, said, days, save: keep }: DateDialogProps) {
  const day = useDay(due ?? '')
  const save = () => {
    if (day.isWhole()) keep(day.value || null)
  }
  const pressed = (event: KeyboardEvent) => {
    if (!isPressed('keepTheLine', event.nativeEvent)) return
    event.preventDefault()
    save()
  }
  return (
    <Dialog
      title={due === null ? 'Give it a date' : 'Move the date'}
      subtitle={title}
      width="large"
      initialFocusRef={day.field}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        {
          content: 'Save',
          buttonType: 'primary',
          disabled: day.value === (due ?? '') && !day.isHalfWritten,
          onClick: save,
        },
      ]}
    >
      <ActionList variant="full" className={styles.Days}>
        {days.map(({ name, said, on }) => (
          <ActionList.Item key={on} onSelect={() => keep(on)}>
            {name}
            <ActionList.TrailingVisual>{` ${said}`}</ActionList.TrailingVisual>
          </ActionList.Item>
        ))}
      </ActionList>
      <DayField
        of={day}
        label="Another day"
        caption={due === null ? 'It has no date.' : `${said} Empty takes the date away.`}
        pressed={pressed}
      />
    </Dialog>
  )
}

export const boxes = {
  date: ({ change }: { change: Open }) => <DateDialog {...change.open} title={change.title} save={moveTo} />,
  step: StepDialog,
  milestone: MilestoneDialog,
  'milestone day': MilestoneDayDialog,
}
