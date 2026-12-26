import { Lines, Rows, Title } from '../../shared/opening/bones'
import { PageLayout, SkeletonBox } from '../../ui'

export const DayWaits = () => (
  <PageLayout containerWidth="xlarge">
    <PageLayout.Header>
      <Title width="20rem" />
      <SkeletonBox width="28rem" />
    </PageLayout.Header>
    <PageLayout.Content>
      <Rows />
    </PageLayout.Content>
    <PageLayout.Pane position="end" aria-label="Beside the day">
      <Lines />
    </PageLayout.Pane>
  </PageLayout>
)
