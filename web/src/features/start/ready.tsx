import type { ReactNode } from 'react'
import { toTheDay } from '../../history'
import { AlertIcon, CheckCircleIcon, DeviceDesktopIcon, KeyIcon, Text } from '../../ui'
import { Card, Guide, Muted, Says } from './card'
import { folderOf } from './folder'
import styles from './start.module.css'
import type { Kept, Way } from './steps'

interface ReadyProps {
  place: string
  way: Way
  copy: Kept | null
  isMac: boolean
}

const NO_COPY = 'You have no copy of it yet.'

const onAStick = ({ file, at, stick }: Kept) =>
  stick === null ? `${at}, the copy you saved on this computer` : `${file}, the copy you saved on ${stick}`

function opened(way: Way, copy: Kept | null) {
  if (way.is === 'password')
    return {
      name: 'Your password',
      says: 'On a new computer, and here after you lock your brain',
      lost: 'the password',
    }
  if (way.is === 'gpg') return { name: 'Your GPG key', says: way.whose, lost: 'the key' }
  return { name: 'Your key file', says: copy ? onAStick(copy) : NO_COPY, lost: 'the key file' }
}

const Fact = ({ of, name, says }: { of: string; name: string; says: string }) => (
  <>
    <Text as="dt" size="large" className={styles.Of}>
      {of}
    </Text>
    <dd className={styles.Fact}>
      <Text as="div" size="large">
        {name}
      </Text>
      <Muted>{says}</Muted>
    </dd>
  </>
)

const Note = ({ icon, children }: { icon: ReactNode; children: ReactNode }) => (
  <li className={styles.Note}>
    <span className={styles.Sign}>{icon}</span>
    <Says>{children}</Says>
  </li>
)

export function Ready({ place, way, copy, isMac }: ReadyProps) {
  const folder = folderOf(place)
  const { name, says, lost } = opened(way, copy)
  return (
    <Card
      icon={<CheckCircleIcon size={24} />}
      tone="good"
      title="Your brain is ready"
      then={{ name: 'Go to your day', go: toTheDay }}
    >
      <dl className={styles.Facts}>
        <Fact of="Where it is" name={`The folder ${folder?.name}, in ${folder?.within}`} says={place} />
        <Fact of="What opens it" name={name} says={says} />
      </dl>
      <ul className={styles.Notes}>
        <Note icon={<AlertIcon />}>
          <strong>Your pages are on this computer alone.</strong> If it is lost, so are they, and {lost} does not bring
          them back. You can keep a second copy online, in a private place of your own, which also brings your brain to
          another computer. The guide <Guide to="second">Use Pinax on a second machine</Guide> says how.
        </Note>
        {way.is === 'gpg' && (
          <Note icon={<KeyIcon />}>
            <strong>Keep a copy of your GPG key off this computer.</strong> Without it, nobody can open your brain on
            another one. If you have such a copy already, there is nothing to do.
          </Note>
        )}
        {way.is === 'file' && !copy && (
          <Note icon={<KeyIcon />}>
            <strong>Its key is on this computer alone.</strong> Without a copy of it, nobody can open your brain on
            another one. The guide <Guide to="key">on keeping its key</Guide> says how to save one later.
          </Note>
        )}
        <Note icon={<DeviceDesktopIcon />}>
          <strong>
            If this computer is taken while your brain is open, only an encrypted disk protects your pages.
          </strong>{' '}
          {isMac
            ? 'To see whether yours is encrypted, open System Settings, then Privacy & Security: FileVault says whether it is on.'
            : 'To see whether yours is encrypted, open the program Disks and choose the disk of this computer: its largest part says “LUKS” when it is encrypted.'}
        </Note>
      </ul>
    </Card>
  )
}
