import { Heading, PageLayout } from '../ui'
import { Said } from './said'

export const ClosedScreen = ({ title, says }: { title: string; says: string }) => (
  <PageLayout containerWidth="large">
    <PageLayout.Content>
      <Heading as="h1">{title}</Heading>
      <Said text={says} />
    </PageLayout.Content>
  </PageLayout>
)
