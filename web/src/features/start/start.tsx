import { useCallback, useEffect, useState } from 'react'
import { desktop } from '../../desktop'
import type { Answers } from '../../generated'
import { toTheDay } from '../../history'
import { type NotBrought, OnItsWay, WhatAddress } from './address'
import { NO_ANSWER, begins, connections, makes, words } from './asks'
import { Connect } from './connect'
import { Saved, SaveACopy } from './copy'
import { Opens } from './opens'
import { ChooseThePassword } from './password'
import { Programs } from './programs'
import { Ready } from './ready'
import { type Begins, type Connections, type Kept, NOTHING_TYPED, type Typing, type Way, isOffered } from './steps'
import { Welcome } from './welcome'
import { Where } from './where'
import { WhatName } from './who'

type Step =
  | 'welcome'
  | 'programs'
  | 'address'
  | 'bringing'
  | 'who'
  | 'where'
  | 'opens'
  | 'password'
  | 'save'
  | 'saved'
  | 'connect'
  | 'ready'

type Wants = 'make' | 'open'

const nobody = { name: '', address: '' }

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
  const [who, setWho] = useState(nobody)
  const [place, setPlace] = useState('')
  const [address, setAddress] = useState('')
  const [keptIn, setKeptIn] = useState('')
  const [notBrought, setNotBrought] = useState<NotBrought | null>(null)
  const [way, setWay] = useState<Way>({ is: 'password' })
  const [typing, setTyping] = useState(NOTHING_TYPED)
  const [copy, setCopy] = useState<Kept | null>(null)
  const [made, setMade] = useState('')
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
  const looks = (wants: Wants) =>
    during(async () => {
      setWants(wants)
      const now = await begins()
      setStillMissing(first !== null && at === 'programs' && isTheSame(first, now))
      setFirst(now)
      if (place === '') setPlace(now.place)
      if (keptIn === '') setKeptIn(now.place)
      if (!isHere(now)) return goes('programs')
      if (wants === 'make') return goes(now.is_named ? 'where' : 'who')
      if (now.bringing) {
        setAddress(now.bringing.address)
        setKeptIn(now.bringing.place)
      }
      goes(now.bringing ? 'bringing' : 'address')
    })
  const type = (typed: Partial<Typing>) => setTyping((was) => ({ ...was, ...typed }))
  const offers = () =>
    during(async () => {
      if (typing.words === '') type({ words: await words() })
      goes('password')
    })
  const nearsTheEnd = async () => {
    const now = await connections().catch(() => null)
    setStand(now)
    goes(now && isOffered(now) ? 'connect' : 'ready')
  }
  const make = (opens: Answers['make']['opens']) =>
    during(async () => {
      const said = await makes({ place, who: first?.is_named ? null : who, opens })
      if ('refused' in said) return setFailed(said.refused)
      setMade(said.made.place)
      if (way.is === 'file') return goes('save')
      await nearsTheEnd()
    })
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
    case 'who':
      return <WhatName key={at} who={who} change={setWho} back={() => goes('welcome')} then={() => goes('where')} />
    case 'where':
      return (
        <Where
          {...shared}
          key={at}
          place={place}
          change={setPlace}
          chooses={app?.folder ?? null}
          during={during}
          back={() => goes(first.is_named ? 'welcome' : 'who')}
          then={() => goes('opens')}
        />
      )
    case 'opens':
      return (
        <Opens
          {...shared}
          key={at}
          keys={first.keys}
          way={way}
          change={setWay}
          back={() => goes('where')}
          then={() => {
            if (way.is === 'password') void offers()
            else void make(way.is === 'gpg' ? { gpg: way.id } : 'file')
          }}
        />
      )
    case 'password':
      return (
        <ChooseThePassword
          {...shared}
          key={at}
          typing={typing}
          type={type}
          during={during}
          back={() => goes('opens')}
          make={(password) => void make({ password })}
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
          without={() => void during(nearsTheEnd)}
          saved={(kept) => {
            setCopy(kept)
            goes('saved')
          }}
        />
      )
    case 'saved':
      return copy && <Saved key={at} copy={copy} another={() => goes('save')} then={() => void during(nearsTheEnd)} />
    case 'connect':
      return (
        stand && (
          <Connect
            key={at}
            first={stand}
            then={(now) => {
              setStand(now)
              goes('ready')
            }}
          />
        )
      )
    case 'ready':
      return <Ready key={at} place={made} way={way} copy={copy} connections={stand} isMac={first.is_mac} />
  }
}
