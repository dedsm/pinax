import type { Shut } from '../opening'
import { Heading, PageLayout } from '../ui'
import { Said } from './said'

export const WHY: Record<Shut, string> = {
  used: 'This address was already used, and it works once.',
  'no key': 'This address holds no key.',
  ended: 'The `pinax web` that opened this page has ended.',
  silent: '`pinax web` does not answer.',
}

export const ShutScreen = ({ why }: { why: Shut }) => (
  <PageLayout containerWidth="large">
    <PageLayout.Content>
      <Heading as="h1">Not open</Heading>
      <Said text={WHY[why]} />
      <Said text="Stop `pinax web` and run it again, then open the address it prints." />
    </PageLayout.Content>
  </PageLayout>
)
