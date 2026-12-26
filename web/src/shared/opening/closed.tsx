import { type ReactNode, use } from 'react'
import type { Closed } from '../../generated'
import { AlertIcon, Blankslate, DatabaseIcon, LockIcon, TelescopeIcon } from '../../ui'
import { pathAt } from '../address'
import { Words, code } from '../text/said'
import styles from './closed.module.css'
import { Finding } from './finding'
import type { Lost } from './visit'

type Why = 'locked' | 'absent' | 'unreadable'

const ICONS: Record<Why, ReactNode> = {
  locked: <LockIcon size={24} />,
  absent: <DatabaseIcon size={24} />,
  unreadable: <AlertIcon size={24} />,
}

interface NoPageProps {
  icon: ReactNode
  title: string
  says: string
  children?: ReactNode
}

export const NoPage = ({ icon, title, says, children }: NoPageProps) => (
  <main className={styles.Ground}>
    <div className={styles.Sheet}>
      <Blankslate spacious>
        <Blankslate.Visual>{icon}</Blankslate.Visual>
        <Blankslate.Heading as="h1">{title}</Blankslate.Heading>
        <Blankslate.Description>
          <Words text={says} />
        </Blankslate.Description>
        {children}
      </Blankslate>
    </div>
  </main>
)

const holds = (needs: Closed['needs'], lost: Lost | null) => (needs === 'run' ? lost !== 'ended' : lost === null)

export const ClosedScreen = ({ why, closed, lost }: { why: Why; closed: Closed; lost: Lost | null }) => (
  <NoPage
    icon={ICONS[why]}
    title={closed.title}
    says={holds(closed.needs, lost) ? `${closed.says} ${closed.then}` : closed.says}
  />
)

const MAY_BE_GONE = 'It may have been renamed or removed.'

export function MissingScreen({ address, isHidden }: { address: string; isHidden: boolean }) {
  const find = use(Finding)
  return (
    <NoPage
      icon={<TelescopeIcon size={24} />}
      title="There is no page here"
      says={isHidden ? MAY_BE_GONE : `Nothing in your store is at ${code(pathAt(address))}. ${MAY_BE_GONE}`}
    >
      {find && <Blankslate.DefaultAction onClick={find}>Find a page</Blankslate.DefaultAction>}
    </NoPage>
  )
}
