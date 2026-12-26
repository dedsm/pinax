import { type KeyboardEvent, useId, useRef, useState } from 'react'
import type { PageNamed } from '../../generated'
import { Field, Refused, onALine } from '../../shared/saving/asked'
import styles from '../../shared/saving/asked.module.css'
import { leave } from '../../shared/saving/saving'
import { isPressed } from '../../shared/shortcuts'
import { Dialog, FormControl, TextInput } from '../../ui'
import { PagePicker } from '../find'
import { type Note, start } from './changes'

export function ProjectDialog({ note }: { note: Note }) {
  const [title, setTitle] = useState(note.name)
  const [under, setUnder] = useState<PageNamed | null>(null)
  const [step, setStep] = useState('')
  const field = useRef<HTMLInputElement>(null)
  const label = useId()
  const isUnnamed = title.trim() === ''
  const save = () => start(note, { title: title.trim(), under: under?.path ?? null, step: step.trim() || null })
  const pressed = (event: KeyboardEvent) => {
    if (!isPressed('keepTheLine', event.nativeEvent)) return
    event.preventDefault()
    if (!isUnnamed) save()
  }
  return (
    <Dialog
      title="A new project"
      width="large"
      initialFocusRef={field}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        { content: 'Start it', buttonType: 'primary', disabled: isUnnamed, onClick: save },
      ]}
    >
      <div className={styles.Form}>
        <FormControl>
          <FormControl.Label>What is it called?</FormControl.Label>
          <TextInput
            ref={field}
            block
            value={title}
            onChange={(event) => setTitle(onALine(event.target.value))}
            onKeyDown={pressed}
          />
        </FormControl>
        <Field id={label} label="Under">
          <PagePicker
            among="projects"
            asks="What is it under?"
            labelledBy={label}
            picked={under}
            unpicked="Nothing"
            offersNone
            pick={setUnder}
          />
        </Field>
        <FormControl>
          <FormControl.Label>First step</FormControl.Label>
          <TextInput
            block
            value={step}
            onChange={(event) => setStep(onALine(event.target.value))}
            onKeyDown={pressed}
          />
        </FormControl>
      </div>
      <Refused title="Nothing was changed" />
    </Dialog>
  )
}
