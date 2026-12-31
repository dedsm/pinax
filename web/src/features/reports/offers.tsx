import { REPORTS } from '../../shared/address'
import { Lines, Title } from '../../shared/opening/bones'
import type { Kinds, Place } from '../../shared/opening/offers'
import { PageLayout } from '../../ui'
import { ReportsScreen, TITLE } from './reports'

const ReportsWait = () => (
  <PageLayout containerWidth="medium">
    <PageLayout.Header>
      <Title width="50%" />
    </PageLayout.Header>
    <PageLayout.Content>
      <Lines />
    </PageLayout.Content>
  </PageLayout>
)

export const kinds = {
  reports: { draw: (words) => <ReportsScreen {...words} />, tab: () => TITLE, isNarrow: () => true },
} satisfies Partial<Kinds>

export const place: Place = {
  asks: (address) => (address === REPORTS ? '/api/reports' : null),
  waits: ReportsWait,
  isTold: false,
}
