import type { ReactNode } from 'react'
import { DeviceDesktopIcon } from '../../ui'
import { Says } from './card'
import styles from './start.module.css'

export const Note = ({ icon, children }: { icon: ReactNode; children: ReactNode }) => (
  <li className={styles.Note}>
    <span className={styles.Sign}>{icon}</span>
    <Says>{children}</Says>
  </li>
)

export const OfTheDisk = ({ isMac }: { isMac: boolean }) => (
  <Note icon={<DeviceDesktopIcon />}>
    <strong>If this computer is taken while your brain is open, only an encrypted disk protects your pages.</strong>{' '}
    {isMac
      ? 'To see whether yours is encrypted, open System Settings, then Privacy & Security, then FileVault: it says whether it is turned on.'
      : 'To see whether yours is encrypted, open the program Disks and choose the disk of this computer: its largest part says “LUKS” when it is encrypted.'}
  </Note>
)
