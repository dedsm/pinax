import { type KeyboardEvent, useRef, useState } from 'react'
import { Refused, onALine } from '../../shared/saving/asked'
import styles from '../../shared/saving/asked.module.css'
import { leave, placeOf } from '../../shared/saving/saving'
import { isPressed } from '../../shared/shortcuts'
import { Button, Dialog, FormControl, PlusIcon, TextInput, Textarea } from '../../ui'
import { askToDecide, decide } from './changes'

const ADD_A_DECISION = 'Add a decision'

export function DecisionButton({ path, title }: { path: string; title: string }) {
  const place = placeOf(path, 'decision')
  return (
    <Button
      variant="invisible"
      size="small"
      leadingVisual={PlusIcon}
      data-changes={place}
      onClick={() => askToDecide(place, path, title)}
    >
      {ADD_A_DECISION}
    </Button>
  )
}

export function DecisionDialog({ title }: { title: string }) {
  const [what, setWhat] = useState('')
  const [why, setWhy] = useState('')
  const field = useRef<HTMLInputElement>(null)
  const isEmpty = what.trim() === ''
  const save = () => decide(what, why)
  const pressed = (event: KeyboardEvent, keeps: 'keep' | 'keepTheLine') => {
    if (!isPressed(keeps, event.nativeEvent)) return
    event.preventDefault()
    if (!isEmpty) save()
  }
  return (
    <Dialog
      title={ADD_A_DECISION}
      subtitle={title}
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
          <FormControl.Label>What was decided?</FormControl.Label>
          <TextInput
            ref={field}
            block
            value={what}
            onChange={(event) => setWhat(onALine(event.target.value))}
            onKeyDown={(event) => pressed(event, 'keepTheLine')}
          />
        </FormControl>
        <FormControl>
          <FormControl.Label>Why?</FormControl.Label>
          <Textarea
            block
            rows={3}
            resize="vertical"
            value={why}
            onChange={(event) => setWhy(event.target.value)}
            onKeyDown={(event) => pressed(event, 'keep')}
          />
          <FormControl.Caption>In half a year this is the part you will look for.</FormControl.Caption>
        </FormControl>
      </div>
      <Refused title="Nothing was changed" />
    </Dialog>
  )
}
