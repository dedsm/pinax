import { Rows, Title } from '../../shared/opening/bones'
import { PageLayout, SkeletonBox } from '../../ui'
import styles from './waits.module.css'

export const ListWaits = () => (
  <PageLayout containerWidth="large">
    <PageLayout.Header>
      <Title width="30%" />
    </PageLayout.Header>
    <PageLayout.Content>
      <SkeletonBox className={styles.Narrow} height="2rem" />
      <SkeletonBox className={styles.Group} width="8rem" />
      <Rows />
    </PageLayout.Content>
  </PageLayout>
)
