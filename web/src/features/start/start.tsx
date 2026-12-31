import { useCallback, useEffect, useState } from 'react'
import { desktop } from '../../desktop'
import type { Answers } from '../../generated'
import { toTheDay } from '../../history'
import { type NotBrought, OnItsWay, WhatAddress } from './address'
import { NO_ANSWER, begins, connections, makes, words } from './asks'
import { Saved, SaveACopy } from './copy'
import { MakeIt } from './make'
import { Programs } from './programs'
import { Ready } from './ready'
import {
  type Begins,
  type Connections,
  type Kept,
  NOTHING_CHOSEN,
  NOTHING_TYPED,
  type OpenedBy,
  type ReadyStore,
  type Typing,
} from './steps'
import { Welcome } from './welcome'

type Step = 'welcome' | 'programs' | 'address' | 'bringing' | 'make' | 'save' | 'saved' | 'ready'

type Wants = 'make' | 'open'

let step: Step = 'welcome'

export const isUnderWay = () => step !== 'welcome'

const isHere = ({ programs }: Begins) => programs.every((program) => program.is_here)

const isTheSame = (was: Begins, now: Begins) =>
  was.programs.every(({ is_here }, at) => is_here === now.programs[at]?.is_here)

export function FirstStartScreen() {
  const [at, setAt] = useState<Step>('welcome')
  const [first, setFirst] = useState<Begins | null>(null)
  const [wants, setWants] = useState<Wants>('make')
  const [isStillMissing, setStillMissing] = useState(false)
  const [place, setPlace] = useState('')
  const [address, setAddress] = useState('')
  const [keptIn, setKeptIn] = useState('')
  const [notBrought, setNotBrought] = useState<NotBrought | null>(null)
  const [by, setBy] = useState(NOTHING_CHOSEN)
  const [typing, setTyping] = useState(NOTHING_TYPED)
  const [copy, setCopy] = useState<Kept | null>(null)
  const [made, setMade] = useState<ReadyStore | null>(null)
  const [stand, setStand] = useState<Connections | null>(null)
  const [isBusy, setBusy] = useState(false)
  const [failed, setFailed] = useState<string | null>(null)
  useEffect(() => {
    step = at
    return () => {
      step = 'welcome'
    }
  }, [at])

  const goes = (to: Step) => {
    setFailed(null)
    setAt(to)
  }
  const isNotBrought = useCallback((why: NotBrought | null) => {
    setNotBrought(why)
    setFailed(null)
    setAt('address')
  }, [])
  const during = async (does: () => Promise<void>) => {
    if (isBusy) return
    setBusy(true)
    setFailed(null)
    try {
      await does()
    } catch (why) {
      if (why instanceof Error && why.message === 'missing') return toTheDay()
      setFailed(NO_ANSWER)
    } finally {
      setBusy(false)
    }
  }
  const type = (typed: Partial<Typing>) => setTyping((was) => ({ ...was, ...typed }))
  const looks = (wants: Wants) =>
    during(async () => {
      setWants(wants)
      const now = await begins()
      setStillMissing(first !== null && at === 'programs' && isTheSame(first, now))
      setFirst(now)
      if (place === '') setPlace(now.place)
      if (keptIn === '') setKeptIn(now.place)
      if (!isHere(now)) return goes('programs')
      if (wants === 'make') {
        if (typing.words === '') type({ words: await words() })
        return goes('make')
      }
      if (now.bringing) {
        setAddress(now.bringing.address)
        setKeptIn(now.bringing.place)
      }
      goes(now.bringing ? 'bringing' : 'address')
    })
  const opensBy = (now: Partial<OpenedBy>) => setBy((was) => ({ ...was, ...now }))
  const ends = async () => {
    setStand(await connections().catch(() => null))
    goes('ready')
  }
  const make = async (opens: Answers['make']['opens']) => {
    const said = await makes({ place, opens })
    if ('refused' in said) return setFailed(said.refused)
    setMade(said.made)
    if (opens === 'file') return goes('save')
    await ends()
  }
  const app = desktop()

  if (at === 'welcome' || first === null)
    return <Welcome make={() => void looks('make')} open={() => void looks('open')} failed={failed} />
  const shared = { isBusy, failed }
  switch (at) {
    case 'programs':
      return (
        <Programs {...shared} key={at} first={first} isStillMissing={isStillMissing} again={() => void looks(wants)} />
      )
    case 'address':
      return (
        <WhatAddress
          {...shared}
          key={at}
          address={address}
          changeAddress={setAddress}
          place={keptIn}
          change={setKeptIn}
          chooses={app?.folder ?? null}
          during={during}
          failure={notBrought}
          back={() => {
            setNotBrought(null)
            goes('welcome')
          }}
          then={() => goes('bringing')}
        />
      )
    case 'bringing':
      return <OnItsWay key={at} address={address} place={keptIn} ended={isNotBrought} />
    case 'make':
      return (
        <MakeIt
          {...shared}
          key={at}
          usual={first.place}
          place={place}
          change={setPlace}
          chooses={app?.folder ?? null}
          during={during}
          keys={first.keys}
          by={by}
          opensBy={opensBy}
          typing={typing}
          type={type}
          back={() => goes('welcome')}
          make={make}
        />
      )
    case 'save':
      return (
        <SaveACopy
          {...shared}
          key={at}
          usual={first.copy}
          isMac={first.is_mac}
          chooses={app?.file ?? null}
          during={during}
          without={() => void during(ends)}
          saved={(kept) => {
            setCopy(kept)
            goes('saved')
          }}
        />
      )
    case 'saved':
      return copy && <Saved key={at} copy={copy} another={() => goes('save')} then={() => void during(ends)} />
    case 'ready':
      return (
        made && (
          <Ready
            key={at}
            title="Your brain is ready"
            ready={made}
            stood={stand}
            isMadeHere
            hasNoCopy={by.isFile && copy === null}
          />
        )
      )
  }
}
