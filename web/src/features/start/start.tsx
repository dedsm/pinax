import { useEffect, useState } from 'react'
import { desktop } from '../../desktop'
import type { Answers } from '../../generated'
import { toTheDay } from '../../history'
import { NO_ANSWER, begins, makes, words } from './asks'
import { Saved, SaveACopy } from './copy'
import { Opens } from './opens'
import { ChooseThePassword } from './password'
import { Programs } from './programs'
import { Ready } from './ready'
import { type Begins, type Kept, NOTHING_TYPED, type Typing, type Way } from './steps'
import { Welcome } from './welcome'
import { Where } from './where'
import { WhatName } from './who'

type Step = 'welcome' | 'programs' | 'who' | 'where' | 'opens' | 'password' | 'save' | 'saved' | 'ready'

const nobody = { name: '', address: '' }

let step: Step = 'welcome'

export const isUnderWay = () => step !== 'welcome'

const isHere = ({ programs }: Begins) => programs.every((program) => program.is_here)

const isTheSame = (was: Begins, now: Begins) =>
  was.programs.every(({ is_here }, at) => is_here === now.programs[at]?.is_here)

export function FirstStartScreen() {
  const [at, setAt] = useState<Step>('welcome')
  const [first, setFirst] = useState<Begins | null>(null)
  const [isStillMissing, setStillMissing] = useState(false)
  const [who, setWho] = useState(nobody)
  const [place, setPlace] = useState('')
  const [way, setWay] = useState<Way>({ is: 'password' })
  const [typing, setTyping] = useState(NOTHING_TYPED)
  const [copy, setCopy] = useState<Kept | null>(null)
  const [made, setMade] = useState('')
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
  const looks = () =>
    during(async () => {
      const now = await begins()
      setStillMissing(first !== null && at === 'programs' && isTheSame(first, now))
      setFirst(now)
      if (place === '') setPlace(now.place)
      if (isHere(now)) goes(now.is_named ? 'where' : 'who')
      else goes('programs')
    })
  const type = (typed: Partial<Typing>) => setTyping((was) => ({ ...was, ...typed }))
  const offers = () =>
    during(async () => {
      if (typing.words === '') type({ words: await words() })
      goes('password')
    })
  const make = (opens: Answers['make']['opens']) =>
    during(async () => {
      const said = await makes({ place, who: first?.is_named ? null : who, opens })
      if ('refused' in said) return setFailed(said.refused)
      setMade(said.made.place)
      goes(way.is === 'file' ? 'save' : 'ready')
    })
  const app = desktop()

  if (at === 'welcome' || first === null) return <Welcome begin={() => void looks()} failed={failed} />
  const shared = { isBusy, failed }
  switch (at) {
    case 'programs':
      return <Programs {...shared} key={at} first={first} isStillMissing={isStillMissing} again={() => void looks()} />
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
          without={() => goes('ready')}
          saved={(kept) => {
            setCopy(kept)
            goes('saved')
          }}
        />
      )
    case 'saved':
      return copy && <Saved key={at} copy={copy} another={() => goes('save')} then={() => goes('ready')} />
    case 'ready':
      return <Ready key={at} place={made} way={way} copy={copy} isMac={first.is_mac} />
  }
}
