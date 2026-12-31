import { useState } from 'react'
import { chosenFile } from '../../file'
import type { Closed } from '../../generated'
import { toTheDay } from '../../history'
import { readUnlessFollowed } from '../../shared/opening/opening'
import { CheckCircleIcon, KeyIcon, LockIcon, PersonIcon } from '../../ui'
import { NO_ANSWER, opens as asksToOpen, connections } from './asks'
import { Card, Choice, Says, Wrong } from './card'
import { Connect } from './connect'
import { Connected } from './facts'
import { folderOf } from './folder'
import { OfTheDisk } from './notes'
import styles from './start.module.css'
import { type Connections, isOffered } from './steps'
import { Typed } from './typed'

type Opens = NonNullable<Closed['opens']>

type By = 'password' | 'gpg' | 'file'

const CALLED: Record<By, string> = { password: 'password', gpg: 'GPG key', file: 'key file' }

const NOT_OPENED = 'Your brain could not be opened'

const NOT_ITS_PASSWORD = 'This password does not open your brain. Nothing was changed.'

const TRY_AGAIN =
  'Look for a wrong letter, a capital or a missing space, and try again as often as you like. Nobody can reset it.'

const LARGEST_KEY = 65536

let isOpening = false

export const isJustOpened = () => isOpening

async function bytesOf(file: File) {
  return Array.from(new Uint8Array(await file.slice(0, LARGEST_KEY).arrayBuffer()))
}

interface Failure {
  says: string
  detail: string | null
}

const WRONG_FILE: Failure = { says: 'This file is not the key of your brain. Nothing was changed.', detail: null }

const refusedBy: Record<By, string> = {
  password: 'Nothing was changed. Try again.',
  gpg: 'Your GPG key did not open it. Nothing was changed. Look that the key is here, and try again.',
  file: 'Nothing was changed. Try again.',
}

interface IsOpenProps {
  place: string
  by: By
  stood: Connections | null
  isMac: boolean
}

function IsOpen({ place, by, stood, isMac }: IsOpenProps) {
  const [stand, setStand] = useState(stood)
  const [isAsked, setAsked] = useState(stood !== null && isOffered(stood))
  const folder = folderOf(place)
  if (stand && isAsked)
    return (
      <Connect
        first={stand}
        then={(now) => {
          setStand(now)
          setAsked(false)
        }}
      />
    )
  return (
    <Card
      icon={<CheckCircleIcon size={24} />}
      tone="good"
      title="Your brain is open"
      then={{ name: 'Go to your day', go: toTheDay }}
    >
      <Says>
        {`It is in the folder ${folder?.name}, in ${folder?.within}, and stays open on this computer. You are asked for the ${CALLED[by]} again only after you lock it.`}
      </Says>
      {stand && (
        <dl className={styles.Facts}>
          <Connected connections={stand} />
        </dl>
      )}
      <ul className={styles.Notes}>
        <OfTheDisk isMac={isMac} />
      </ul>
    </Card>
  )
}

const ASKS: Record<By, string> = {
  password: 'What is the password of your brain?',
  gpg: 'Your brain opens with your GPG key',
  file: 'Which file is the key of your brain?',
}

const mayBeAsked = (whose: string | null) => `${whose}. Your computer may ask for its password.`

function saidOf({ place, gpg, is_just_brought: isJustBrought }: Opens, by: By) {
  if (isJustBrought) {
    const its: Record<By, string> = {
      password: 'Its password is the one you chose when you made it.',
      gpg: `Its key is that of ${mayBeAsked(gpg)}`,
      file: 'Its key is the file you saved when you made it, often named pinax.key.',
    }
    return `Your brain is here now, and still locked. ${its[by]}`
  }
  const folder = folderOf(place)
  const which: Record<By, string> = {
    password: '',
    gpg: ` It is the key of ${mayBeAsked(gpg)}`,
    file: ' It is the file you saved when you made this brain, often named pinax.key.',
  }
  return `It is on this computer, in the folder ${folder?.name} in ${folder?.within}. Its ${CALLED[by]} opens it, and it stays open until you lock it again.${which[by]}`
}

const FILE_SAYS = 'The file you saved when you made this brain. It is often named pinax.key.'

export function LockedBrain({ opens }: { opens: Opens }) {
  const [typed, setTyped] = useState('')
  const [wrong, setWrong] = useState<'none' | 'other' | null>(null)
  const [failure, setFailure] = useState<Failure | null>(null)
  const [isBusy, setBusy] = useState(false)
  const [openedBy, setOpenedBy] = useState<{ by: By; stood: Connections | null } | null>(null)
  const main: By = opens.password ? 'password' : opens.gpg === null ? 'file' : 'gpg'

  const open = async (by: By, given: () => Promise<Parameters<typeof asksToOpen>[0]>) => {
    if (isBusy) return
    setBusy(true)
    setWrong(null)
    setFailure(null)
    isOpening = opens.is_just_brought
    const fails = (why: Failure | null) => {
      isOpening = false
      setFailure(why)
      setBusy(false)
    }
    try {
      const said = await asksToOpen(await given())
      if (said === 'wrong') {
        if (by === 'password') setWrong('other')
        return fails(by === 'password' ? null : WRONG_FILE)
      }
      if ('refused' in said) return fails({ says: refusedBy[by], detail: said.refused })
      if ('halted' in said)
        return fails({ says: 'Pinax stopped before every page of it was open.', detail: said.halted })
      if (opens.is_just_brought) setOpenedBy({ by, stood: await connections().catch(() => null) })
      else await readUnlessFollowed()
    } catch {
      fails({ says: NO_ANSWER, detail: null })
    }
  }
  const byPassword = () => {
    if (typed === '') return setWrong('none')
    void open('password', () => Promise.resolve({ password: typed }))
  }
  const byGpg = () => void open('gpg', () => Promise.resolve('gpg'))
  const byFile = () => {
    if (isBusy) return
    void chosenFile().then((file) => file && open('file', async () => ({ file: await bytesOf(file) })))
  }

  if (openedBy) return <IsOpen {...openedBy} place={opens.place} isMac={opens.is_mac} />
  const goes = {
    password: { name: 'Open my brain', go: byPassword },
    gpg: { name: 'Use your GPG key', go: byGpg },
    file: { name: 'Use the key file…', go: byFile },
  }
  return (
    <Card
      icon={<LockIcon size={24} />}
      title={opens.is_just_brought ? ASKS[main] : 'Your brain is locked'}
      then={goes[main]}
      isBusy={isBusy}
      others={
        <>
          {opens.file && main !== 'file' && (
            <Choice
              icon={<KeyIcon size={24} />}
              name="Use the key file instead…"
              says={FILE_SAYS}
              go={byFile}
              isBusy={isBusy}
            />
          )}
          {opens.gpg !== null && main !== 'gpg' && (
            <Choice
              icon={<PersonIcon size={24} />}
              name="Use your GPG key instead"
              says={mayBeAsked(opens.gpg)}
              go={byGpg}
              isBusy={isBusy}
            />
          )}
        </>
      }
    >
      {failure && <Wrong {...failure} title={NOT_OPENED} />}
      <Says>{saidOf(opens, main)}</Says>
      {main === 'password' && (
        <div className={styles.After}>
          <Typed
            label="Password"
            shows="Show the password"
            hides="Hide the password"
            value={typed}
            wrong={wrong && (wrong === 'none' ? 'Type the password of your brain.' : NOT_ITS_PASSWORD)}
            caption={wrong === 'other' && TRY_AGAIN}
            change={(value) => {
              setTyped(value)
              setWrong(null)
            }}
          />
        </div>
      )}
    </Card>
  )
}
