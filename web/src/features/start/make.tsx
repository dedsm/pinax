import { useState } from 'react'
import type { Answers } from '../../generated'
import { FormControl, KeyIcon, LockIcon, Radio, RadioGroup, SegmentedControl } from '../../ui'
import { Advanced } from './advanced'
import { words } from './asks'
import { Box } from './box'
import { Card, Says, Wrong } from './card'
import { Fact } from './facts'
import { Password, useWeighed } from './password'
import { PlaceField, type PlaceProps, usePlace } from './place'
import styles from './start.module.css'
import type { Begins, Doing, OpenedBy, Typing } from './steps'

type Keys = Begins['keys']

interface KeyFoundProps {
  keys: Keys
  chosen: string
  choose: (id: string) => void
  isBusy: boolean
}

const KeyFound = ({ keys, chosen, choose, isBusy }: KeyFoundProps) => (
  <>
    <Fact of="Found here" says={keys.length === 1 ? 'There is no new password to keep' : null}>
      {keys.length === 1 ? (
        keys[0]?.whose
      ) : (
        <RadioGroup name="key">
          <RadioGroup.Label visuallyHidden>Which GPG key</RadioGroup.Label>
          {keys.map(({ id, whose }) => (
            <FormControl key={id} disabled={isBusy}>
              <Radio className={styles.Radio} value={id} checked={id === chosen} onChange={() => choose(id)} />
              <FormControl.Label className={styles.Way}>{whose}</FormControl.Label>
            </FormControl>
          ))}
        </RadioGroup>
      )}
    </Fact>
    <div className={styles.After}>
      <Says>
        <strong>Keep a copy of this key off this computer.</strong> Whoever loses it loses the brain. If you have no
        copy, or do not know this key, take a password.
      </Says>
    </div>
  </>
)

const ByAFile = () => (
  <Says>
    <strong>A key file opens it.</strong> The next screen saves a copy of it where you say. Whoever has that file can
    open your brain, and whoever loses it cannot open it on another computer.
  </Says>
)

interface MakeProps extends Doing, PlaceProps {
  usual: string
  keys: Keys
  by: OpenedBy
  opensBy: (by: Partial<OpenedBy>) => void
  typing: Typing
  type: (typed: Partial<Typing>) => void
  back: () => void
  make: (opens: Answers['make']['opens']) => Promise<void>
}

export function MakeIt({ usual, keys, by, opensBy, typing, type, back, make, isBusy, failed, ...asked }: MakeProps) {
  const [isOpen, setOpen] = useState(false)
  const at = usePlace(asked)
  const weighed = useWeighed(typing)
  const { during } = asked
  const hasKeys = keys.length > 0
  const key = by.gpg ?? keys[0]?.id ?? ''
  const is = by.isFile ? 'file' : hasKeys && !by.isPassword ? 'gpg' : 'password'
  const opening = async (): Promise<Answers['make']['opens'] | null> => {
    if (is === 'file') return 'file'
    if (is === 'gpg') return { gpg: key }
    const password = await weighed.taken()
    return password === null ? null : { password }
  }
  const go = () =>
    during(async () => {
      const opens = await opening()
      if (opens === null) return
      if ((await at.takes(at.place)) === null) return setOpen(true)
      await make(opens)
    })
  const others = () => void during(async () => type({ words: await words() }))
  const isPlain = !hasKeys && is === 'password'
  return (
    <Card
      icon={is === 'password' ? <LockIcon size={24} /> : <KeyIcon size={24} />}
      title={isPlain ? 'Choose the password of your brain' : 'What should open your brain?'}
      back={back}
      then={{ name: 'Make my brain', go: () => void go() }}
      isBusy={isBusy}
    >
      <Says>
        You need it on a new computer, and after you lock your brain.
        {isPlain && <strong> Nobody can reset it.</strong>}
      </Says>
      {failed !== null && <Wrong title="Your brain could not be made" says={failed} />}
      {hasKeys && !by.isFile && (
        <SegmentedControl
          aria-label="What opens it"
          className={styles.Which}
          onChange={(at) => opensBy({ isPassword: at === 1 })}
        >
          <SegmentedControl.Button selected={is === 'gpg'}>Your GPG key</SegmentedControl.Button>
          <SegmentedControl.Button selected={is === 'password'}>A password</SegmentedControl.Button>
        </SegmentedControl>
      )}
      {is === 'file' && <ByAFile />}
      {is === 'gpg' && <KeyFound keys={keys} chosen={key} choose={(gpg) => opensBy({ gpg })} isBusy={isBusy} />}
      {is === 'password' && (
        <>
          <Password typing={typing} type={type} weighed={weighed} others={others} isBusy={isBusy} />
          <div className={styles.After}>
            <Says>
              <strong>Put it away now,</strong> in a password manager or on paper, somewhere else than on this computer.
              {!isPlain && ' Nobody can reset it.'}
            </Says>
          </div>
        </>
      )}
      <Advanced
        says={`Open it with a key file, or keep it in another folder than ${usual}.`}
        isOpen={isOpen}
        turns={setOpen}
      >
        <PlaceField label="Folder" at={at} usual={usual} />
        <Box
          name="Open it with a key file instead"
          says="If you want the key nowhere online. You keep the file yourself, and need it on each new computer."
          isTicked={by.isFile}
          tick={(isFile) => opensBy({ isFile })}
          isBusy={isBusy}
        />
      </Advanced>
    </Card>
  )
}
