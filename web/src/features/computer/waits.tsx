import { Lines, Title } from '../../shared/opening/bones'
import { PageLayout } from '../../ui'

export const ComputerWaits = () => (
  <PageLayout containerWidth="medium">
    <PageLayout.Header>
      <Title width="50%" />
    </PageLayout.Header>
    <PageLayout.Content>
      <Lines />
    </PageLayout.Content>
  </PageLayout>
)
