import { type KeyboardEvent, useId, useRef, useState } from 'react'
import type { PageNamed } from '../../generated'
import { Field, Refused } from '../../shared/saving/asked'
import styles from '../../shared/saving/asked.module.css'
import { leave } from '../../shared/saving/saving'
import { isPressed, signFor } from '../../shared/shortcuts'
import { Dialog, FormControl, Textarea } from '../../ui'
import { PagePicker } from '../find'
import { capture, type } from './changes'

interface CaptureProps {
  text: string
  about: PageNamed | null
  shuts: number
  now: number
}

export function CaptureDialog({ text, about, shuts, now }: CaptureProps) {
  const [words, setWords] = useState(text)
  const [picked, setPicked] = useState({ page: about, shuts })
  const field = useRef<HTMLTextAreaElement>(null)
  const label = useId()
  const page = picked.shuts === now ? picked.page : null
  const isEmpty = words.trim() === ''
  const save = () => capture(words, page)
  const pressed = (event: KeyboardEvent) => {
    if (!isPressed('keep', event.nativeEvent)) return
    event.preventDefault()
    if (!isEmpty) save()
  }
  return (
    <Dialog
      title="Capture"
      width="large"
      initialFocusRef={field}
      onClose={leave}
      footerButtons={[
        { content: 'Cancel', onClick: leave },
        { content: 'Capture', buttonType: 'primary', disabled: isEmpty, onClick: save },
      ]}
    >
      <div className={styles.Form}>
        <FormControl>
          <FormControl.Label>What is it?</FormControl.Label>
          <Textarea
            ref={field}
            block
            rows={4}
            resize="vertical"
            value={words}
            onChange={({ target }) => {
              setWords(target.value)
              type({ text: target.value, about: page })
            }}
            onKeyDown={pressed}
          />
          <FormControl.Caption>
            {signFor('keep').replace('+', ' and ')} captures it. You can say where it belongs later, in the Inbox.
          </FormControl.Caption>
        </FormControl>
        <Field id={label} label="About">
          <PagePicker
            key={now}
            among="notes"
            asks="What is it about?"
            labelledBy={label}
            picked={page}
            unpicked="Nothing in particular"
            offersNone
            pick={(next) => {
              setPicked({ page: next, shuts: now })
              type({ text: words, about: next })
            }}
          />
        </Field>
      </div>
      <Refused title="It was not captured" />
    </Dialog>
  )
}
