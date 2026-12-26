import { PageLayout, SkeletonBox, Stack } from '../../ui'
import { Lines, Title } from '../opening/bones'
import { EDGE } from './edge'
import sheetStyles from './sheet.module.css'
import styles from './waits.module.css'

export const SheetWaits = () => (
  <Stack as="main" gap="none" padding={EDGE} className={sheetStyles.Page}>
    <div className={sheetStyles.Named}>
      <SkeletonBox className={styles.Kind} />
      <Title width="24rem" />
    </div>
    <div className={sheetStyles.Facts}>
      <div className={sheetStyles.Fact}>
        <SkeletonBox width="20rem" />
      </div>
    </div>
    <div className={sheetStyles.Laid}>
      <PageLayout containerWidth="full" padding="none" columnGap="normal" rowGap="normal">
        <PageLayout.Content as="div" padding="none">
          <div className={`${sheetStyles.Sheet} ${sheetStyles.Text}`}>
            <Lines />
            <Lines />
          </div>
        </PageLayout.Content>
        <PageLayout.Pane aria-label="Beside the page" divider="none" padding="none">
          <div className={sheetStyles.Pane}>
            <Lines />
          </div>
        </PageLayout.Pane>
      </PageLayout>
    </div>
  </Stack>
)
