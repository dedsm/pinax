import { useState } from 'react'
import { FormControl, PersonIcon, Stack, TextInput } from '../../ui'
import { Card, Says } from './card'
import styles from './start.module.css'

interface Who {
  name: string
  address: string
}

interface WhatNameProps {
  who: Who
  change: (who: Who) => void
  back: () => void
  then: () => void
}

export function WhatName({ who, change, back, then }: WhatNameProps) {
  const [isAsked, setAsked] = useState(false)
  const needs = { name: isAsked && !who.name.trim(), address: isAsked && !who.address.trim() }
  const go = () => {
    setAsked(true)
    if (who.name.trim() && who.address.trim()) then()
  }
  return (
    <Card
      icon={<PersonIcon size={24} />}
      title="What name goes on your changes?"
      back={back}
      aside="Next: where your brain is kept."
      then={{ name: 'Go on', go }}
    >
      <Says>
        Pinax notes who made each change, and when. If you keep a copy of your brain online one day, whoever can reach
        it there can read this name and address.
      </Says>
      <Stack gap="spacious" className={styles.Apart}>
        <FormControl>
          <FormControl.Label>Your name</FormControl.Label>
          <TextInput
            block
            autoComplete="name"
            value={who.name}
            onChange={({ target }) => change({ ...who, name: target.value })}
          />
          {needs.name && <FormControl.Validation variant="error">Type a name.</FormControl.Validation>}
        </FormControl>
        <FormControl>
          <FormControl.Label>Your email address</FormControl.Label>
          <TextInput
            block
            type="email"
            autoComplete="email"
            value={who.address}
            onChange={({ target }) => change({ ...who, address: target.value })}
          />
          {needs.address && <FormControl.Validation variant="error">Type an address.</FormControl.Validation>}
          <FormControl.Caption>Nothing is sent to it.</FormControl.Caption>
        </FormControl>
      </Stack>
    </Card>
  )
}
