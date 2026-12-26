import { type KeyboardEvent, useRef, useState } from 'react'
import { FormControl, TextInput } from '../../ui'

export const LAST_DAY = '9999-12-31'

export function useDay(first: string) {
  const [value, setValue] = useState(first)
  const [isHalfWritten, setHalfWritten] = useState(false)
  const [isUnfinished, setUnfinished] = useState(false)
  const field = useRef<HTMLInputElement>(null)
  return {
    value,
    isHalfWritten,
    isUnfinished,
    field,
    type: (day: string) => {
      setValue(day)
      setUnfinished(false)
    },
    look: () => setHalfWritten(field.current?.validity.badInput ?? false),
    isWhole: () => {
      const isWhole = field.current?.validity.valid ?? false
      setUnfinished(!isWhole)
      return isWhole
    },
  }
}

interface DayFieldProps {
  of: ReturnType<typeof useDay>
  label: string
  caption: string
  pressed: (event: KeyboardEvent) => void
}

export const DayField = ({ of, label, caption, pressed }: DayFieldProps) => (
  <FormControl>
    <FormControl.Label>{label}</FormControl.Label>
    <TextInput
      ref={of.field}
      block
      type="date"
      max={LAST_DAY}
      value={of.value}
      onChange={(event) => of.type(event.target.value)}
      onKeyDown={pressed}
      onKeyUp={of.look}
    />
    {of.isUnfinished && (
      <FormControl.Validation variant="error">Write the day, the month and the year.</FormControl.Validation>
    )}
    <FormControl.Caption>{caption}</FormControl.Caption>
  </FormControl>
)
