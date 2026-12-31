import { type ReactNode, useState } from 'react'
import { EyeClosedIcon, EyeIcon, FormControl, TextInput } from '../../ui'

interface TypedProps {
  label: string
  shows: string
  hides: string
  value: string
  wrong: string | null
  caption?: ReactNode
  isNew?: boolean
  change: (value: string) => void
  isLeft?: () => void
}

export function Typed({ label, shows, hides, value, wrong, caption, isNew = false, change, isLeft }: TypedProps) {
  const [isShown, setShown] = useState(false)
  return (
    <FormControl>
      <FormControl.Label>{label}</FormControl.Label>
      <TextInput
        block
        type={isShown ? 'text' : 'password'}
        autoComplete={isNew ? 'new-password' : 'current-password'}
        spellCheck={false}
        value={value}
        onChange={({ target }) => change(target.value)}
        onBlur={isLeft}
        trailingAction={
          <TextInput.Action
            icon={isShown ? EyeClosedIcon : EyeIcon}
            aria-label={isShown ? hides : shows}
            onClick={() => setShown(!isShown)}
          />
        }
      />
      {wrong !== null && <FormControl.Validation variant="error">{wrong}</FormControl.Validation>}
      {caption && <FormControl.Caption>{caption}</FormControl.Caption>}
    </FormControl>
  )
}
