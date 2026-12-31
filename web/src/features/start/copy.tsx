import { useState } from 'react'
import { AlertIcon, CheckCircleIcon, FormControl, KeyIcon, Text, TextInput } from '../../ui'
import { copies } from './asks'
import { Card, Muted, Says, Wrong } from './card'
import styles from './start.module.css'
import type { Doing, During, Kept } from './steps'

interface SaveACopyProps extends Doing {
  usual: string
  chooses: ((name: string) => Promise<string | null>) | null
  during: During
  isMac: boolean
  without: () => void
  saved: (kept: Kept) => void
}

export function SaveACopy({ usual, chooses, during, isMac, without, saved, isBusy, failed }: SaveACopyProps) {
  const [to, setTo] = useState(usual)
  const [wrong, setWrong] = useState<{ title: string; says: string } | null>(null)
  const name = usual.slice(usual.lastIndexOf('/') + 1)
  const save = async () => {
    const at = chooses ? await chooses(name) : to
    if (at === null) return
    await during(async () => {
      const said = await copies({ to: at, replaces: chooses !== null })
      if ('whole' in said) return saved(said.whole)
      setWrong(
        'unwritten' in said
          ? { title: 'The copy could not be saved', says: said.unwritten }
          : { title: 'The copy is not good', says: said.different },
      )
    })
  }
  const told = failed === null ? wrong : { title: 'The copy could not be saved', says: failed }
  return (
    <Card
      icon={<KeyIcon size={24} />}
      title="Save a copy of your key"
      aside="Pinax then checks that it is good."
      beside={{ name: 'Go on without a copy', go: without }}
      then={{ name: `${told ? 'Save it again' : 'Save the copy'}${chooses ? '…' : ''}`, go: () => void save() }}
      isBusy={isBusy}
    >
      <div aria-live="polite" className={styles.Told}>
        {told && <Wrong {...told} />}
      </div>
      <Says>
        Your brain is made, and its key is in it, on this computer alone. Without a copy, nobody can open your brain on
        another computer: not you, and not the makers of Pinax.
      </Says>
      <Says>Save the copy where it is safe when this computer is lost or broken:</Says>
      <ul className={styles.List}>
        <li>
          <strong>On a USB stick</strong> that you keep somewhere else. Put it in now, and{' '}
          {chooses ? 'choose it in the window that opens.' : 'type the folder it shows in, below.'}
        </li>
        <li>
          <strong>In your password manager.</strong> Save the file on this computer first, then attach it to an entry
          there.
        </li>
      </ul>
      {!chooses && (
        <FormControl>
          <FormControl.Label>Where to save it</FormControl.Label>
          <TextInput block spellCheck={false} value={to} onChange={({ target }) => setTo(target.value)} />
          <FormControl.Caption>
            {`The folder of a stick is enough, such as ${isMac ? '/Volumes/STICK' : '/media/you/STICK'}: the file is put in it as ${name}.`}
          </FormControl.Caption>
        </FormControl>
      )}
      <Muted size="large">Whoever has this file can read your brain, so do not send it by mail or in a chat.</Muted>
    </Card>
  )
}

export function Saved({ copy, another, then }: { copy: Kept; another: () => void; then: () => void }) {
  const { file, at, stick } = copy
  const isAway = stick !== null
  return (
    <Card
      icon={isAway ? <CheckCircleIcon size={24} /> : <AlertIcon size={24} />}
      tone={isAway ? 'good' : 'plain'}
      title={isAway ? 'The copy is good' : 'The copy is good, but it is still on this computer'}
      aside="Next: your brain is ready."
      beside={{ name: 'Save another copy', go: another }}
      then={{ name: 'Go on', go: then }}
    >
      <Says>
        Pinax read the file back, and it is the same as your key.
        {!isAway &&
          ' If this computer is lost, though, this file is lost with it. And while it is here, locking your brain protects nothing: whoever has this computer can open it with the file.'}
      </Says>
      <dl className={styles.Facts}>
        <Text as="dt" size="large" className={styles.Of}>
          The copy
        </Text>
        <dd className={styles.Fact}>
          <Text as="div" size="large">
            {isAway ? file : at}
          </Text>
          {isAway && <Muted>{`On the USB stick ${stick}`}</Muted>}
        </dd>
      </dl>
      {isAway ? (
        <Says>
          Eject the stick before you take it out, then keep it somewhere else than this computer. You need it to open
          your brain on another computer.
        </Says>
      ) : (
        <>
          <Says>
            <strong>Now put it away:</strong>
          </Says>
          <ul className={styles.List}>
            <li>Attach the file to an entry in your password manager. Name the entry “Key of my Pinax brain”.</li>
            <li>Look that the file is there, then delete it from this computer.</li>
          </ul>
        </>
      )}
    </Card>
  )
}
