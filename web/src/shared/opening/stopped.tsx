import { Banner, PageLayout, Stack } from '../../ui'
import { EDGE } from '../sheet/edge'
import { Words } from '../text/said'
import styles from './stopped.module.css'
import type { Lost } from './visit'

const SAID: Record<Lost, { title: string; since: (at: string) => string }> = {
  ended: {
    title: 'Pinax has stopped',
    since: (at) =>
      `This is the page as it was at ${at}. It no longer updates, and nothing you change here is kept. ` +
      'Run `pinax web` again and open the address it prints.',
  },
  unwatched: {
    title: 'Pinax cannot follow your store',
    since: (at) =>
      `This is the page as it was at ${at}. It changes only when you reload it. ` +
      'Stop `pinax web`, run it again, and open the new address it prints.',
  },
}

export const Stopped = ({ why, at, isNarrowed }: { why: Lost | null; at: string; isNarrowed: boolean }) => (
  <Stack
    aria-live="polite"
    data-sticks
    className={why ? styles.Over : undefined}
    paddingInline={isNarrowed ? 'none' : EDGE}
  >
    {why && (
      <PageLayout containerWidth="full" rowGap="none" padding={isNarrowed ? 'normal' : 'none'} className={styles.Room}>
        <PageLayout.Header>
          <div className={styles.Line}>
            <Banner variant="warning" title={SAID[why].title} description={<Words text={SAID[why].since(at)} />} />
          </div>
        </PageLayout.Header>
      </PageLayout>
    )}
  </Stack>
)
