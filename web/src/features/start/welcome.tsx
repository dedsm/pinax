import { useId } from 'react'
import { AppIcon, Button, ChevronRightIcon, PlusIcon } from '../../ui'
import { Card, Muted, Says, Wrong } from './card'
import styles from './start.module.css'

export function Welcome({ begin, failed }: { begin: () => void; failed: string | null }) {
  const says = useId()
  return (
    <Card
      icon={<AppIcon />}
      tone="own"
      title="Welcome to Pinax"
      rows={
        <div className={styles.Choice}>
          <div className={styles.Tile}>
            <PlusIcon size={24} />
          </div>
          <div>
            <Button variant="link" className={styles.Chosen} aria-describedby={says} onClick={begin}>
              Make a new brain
            </Button>
            <div id={says}>
              <Muted>If this is your first time with Pinax.</Muted>
            </div>
          </div>
          <ChevronRightIcon />
        </div>
      }
    >
      <Says>
        Pinax keeps your second brain: your goals, your work, the people you meet and what you promised them. It is a
        folder of your own, and what leaves this computer is encrypted. There is none here yet.
      </Says>
      {failed !== null && <Wrong title="Pinax cannot begin" says={failed} />}
    </Card>
  )
}
