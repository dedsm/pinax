import { type KeyboardEvent, useId, useRef, useState } from 'react'
import type { PageNamed } from '../../generated'
import { Field, Refused, onALine } from '../../shared/saving/asked'
import styles from '../../shared/saving/asked.module.css'
import { leave } from '../../shared/saving/saving'
import { isPressed } from '../../shared/shortcuts'
import { Dialog, FormControl, TextInput } from '../../ui'
import { PagePicker } from '../find'
import { DayField, useDay } from '../work'
import { type TaskHere, addTask, putUnder } from './changes'

export function UnderDialog({ task: { title } }: { task: TaskHere }) {
  const [page, setPage] = useState<PageNamed | null>(null)
  const label = useId()
  return (
    <Dialog
      title="Put it under a page"
      subtitle={title}
      width="large"
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        {
          content: 'Save',
          buttonType: 'primary',
          disabled: page === null,
          onClick: () => page && putUnder(page.path),
        },
      ]}
    >
      <Field id={label} label="Under">
        <PagePicker
          among="work"
          asks="What is it under?"
          labelledBy={label}
          picked={page}
          unpicked="Pick a page"
          pick={setPage}
        />
      </Field>
      <Refused title="Nothing was changed" />
    </Dialog>
  )
}

export function NewTaskDialog() {
  const [text, setText] = useState('')
  const [under, setUnder] = useState<PageNamed | null>(null)
  const day = useDay('')
  const field = useRef<HTMLInputElement>(null)
  const label = useId()
  const isEmpty = text.trim() === ''
  const save = () => {
    if (day.isWhole()) addTask(text.trim(), under?.path ?? null, day.value || null)
  }
  const pressed = (event: KeyboardEvent) => {
    if (!isPressed('keepTheLine', event.nativeEvent)) return
    event.preventDefault()
    if (!isEmpty) save()
  }
  return (
    <Dialog
      title="A new task"
      width="large"
      initialFocusRef={field}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        { content: 'Add', buttonType: 'primary', disabled: isEmpty, onClick: save },
      ]}
    >
      <div className={styles.Form}>
        <FormControl>
          <FormControl.Label>What is to be done?</FormControl.Label>
          <TextInput
            ref={field}
            block
            value={text}
            onChange={(event) => setText(onALine(event.target.value))}
            onKeyDown={pressed}
          />
        </FormControl>
        <Field id={label} label="Under">
          <PagePicker
            among="work"
            asks="What is it under?"
            labelledBy={label}
            picked={under}
            unpicked="Nothing"
            offersNone
            pick={setUnder}
          />
        </Field>
        <DayField of={day} label="Due" caption="Leave it empty if there is no hurry." pressed={pressed} />
      </div>
      <Refused title="The task was not added" />
    </Dialog>
  )
}
