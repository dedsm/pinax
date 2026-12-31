import { type ReactNode, useEffect, useState } from 'react'
import { toTheDay } from '../../history'
import { FormControl, LinkIcon, Spinner, Text, TextInput } from '../../ui'
import { NO_ANSWER, brings, stops, whatCame } from './asks'
import { Card, Guide, Says, Wrong } from './card'
import { PlaceField, type PlaceProps, usePlace } from './place'
import styles from './start.module.css'
import type { Doing } from './steps'

export type NotBrought = { git: string } | { why: string }

const TITLE = 'What is the address of your brain?'

const NOT_BROUGHT = 'Your brain could not be brought here'

const WhereItIs = () => (
  <Says>
    It is the place online where you keep your brain, for example a private repository. That website shows the address,
    often under “Clone”.
  </Says>
)

const Failure = ({ of }: { of: NotBrought }) =>
  'git' in of ? (
    <Wrong
      title={NOT_BROUGHT}
      says={
        <>
          The place it is kept in did not let this computer in, or has nothing at this address. Look that the address is
          right. If the place is private, this computer has to sign in there first: the guide{' '}
          <Guide to="signIn">Sign in to a private address</Guide> says how. Nothing was left on this computer.
        </>
      }
      detail={of.git}
    />
  ) : (
    <Wrong title={NOT_BROUGHT} says={of.why} />
  )

interface FieldProps {
  address: string
  change?: (address: string) => void
  wrong?: ReactNode
}

const AddressField = ({ address, change, wrong = null }: FieldProps) => (
  <div className={styles.After}>
    <FormControl>
      <FormControl.Label>Address</FormControl.Label>
      <TextInput
        block
        className={change ? undefined : styles.Held}
        disabled={!change}
        spellCheck={false}
        value={address}
        onChange={({ target }) => change?.(target.value)}
      />
      {wrong !== null && <FormControl.Validation variant="error">{wrong}</FormControl.Validation>}
    </FormControl>
  </div>
)

interface AddressProps extends Doing, PlaceProps {
  address: string
  changeAddress: (address: string) => void
  failure: NotBrought | null
  back: () => void
  then: () => void
}

export function WhatAddress({ address, changeAddress, failure, back, then, isBusy, failed, ...asked }: AddressProps) {
  const [isAsked, setAsked] = useState(false)
  const isEmpty = address.trim() === ''
  const at = usePlace(asked)
  const told = failed === null ? failure : { why: failed }
  const go = async () => {
    setAsked(true)
    if (isEmpty) return
    await asked.during(async () => {
      if ((await at.takes(at.place, (place) => brings({ address, place }))) !== null) then()
    })
  }
  return (
    <Card
      icon={<LinkIcon size={24} />}
      title={TITLE}
      back={back}
      aside="Next: Pinax brings it here, then asks for its password."
      then={{ name: told ? 'Try again' : 'Bring it here', go: () => void go() }}
      isBusy={isBusy}
    >
      {told && <Failure of={told} />}
      <WhereItIs />
      <AddressField
        address={address}
        change={changeAddress}
        wrong={isAsked && isEmpty ? 'Type the address of your brain.' : null}
      />
      <PlaceField label="Keep it in" at={at} />
    </Card>
  )
}

interface OnItsWayProps {
  address: string
  place: string
  ended: (failure: NotBrought | null) => void
}

export function OnItsWay({ address, place, ended }: OnItsWayProps) {
  const [isStopping, setStopping] = useState(false)
  useEffect(() => {
    let isLeft = false
    const waits = async () => {
      let came = null
      while (came === null && !isLeft) came = await whatCame()
      if (isLeft || came === null) return
      if (came === 'stopped') return ended(null)
      if ('here' in came) return toTheDay()
      ended('unfetched' in came ? { git: came.unfetched } : { why: came.refused })
    }
    void waits().catch(() => isLeft || ended({ why: NO_ANSWER }))
    return () => {
      isLeft = true
    }
  }, [ended])
  const stop = () => {
    setStopping(true)
    void stops().catch(() => ended({ why: NO_ANSWER }))
  }
  return (
    <Card
      icon={<LinkIcon size={24} />}
      title={TITLE}
      aside="Next: its password."
      then={{ name: 'Stop', go: stop, isPlain: true }}
      isBusy={isStopping}
    >
      <WhereItIs />
      <AddressField address={address} />
      <Text as="div" role="status" size="large" className={styles.Waits}>
        <Spinner size="small" srText={null} />
        {`Your brain is on its way to ${place}. It can take some minutes.`}
      </Text>
    </Card>
  )
}
