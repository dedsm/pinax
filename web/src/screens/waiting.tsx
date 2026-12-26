import { useLayoutEffect, useState } from 'react'
import { listAt } from '../address'
import { after } from '../clock'
import { DAY } from '../opening'
import { PageLayout, SkeletonBox, Stack } from '../ui'
import { EDGE } from './edge'
import sheetStyles from './sheet.module.css'
import styles from './waiting.module.css'

const SHORT = 300

const ROWS = ['55%', '40%', '55%', '40%', '55%', '40%', '55%']

const LINES = ['60%', '90%', '75%', '90%', '50%']

const SECONDS = ['60%', '70%']

const Title = ({ width }: { width: string }) => <SkeletonBox className={styles.Title} width={width} />

const Rows = () => (
  <div className={styles.Sheet}>
    {ROWS.map((width, at) => (
      <div key={at} className={styles.Row}>
        <SkeletonBox className={styles.Tile} />
        <div className={styles.Said}>
          <SkeletonBox width={width} />
          <SkeletonBox width={SECONDS[at % SECONDS.length]} height="0.75rem" />
        </div>
      </div>
    ))}
  </div>
)

const Lines = () => (
  <div className={styles.Lines}>
    {LINES.map((width, at) => (
      <SkeletonBox key={at} width={width} />
    ))}
  </div>
)

const Day = () => (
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

const List = () => (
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

const Page = () => (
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

function shapeOf(address: string) {
  if (address === DAY) return <Day />
  return listAt(address) === null ? <Page /> : <List />
}

export function WaitingScreen({ address }: { address: string }) {
  const [isLate, setIsLate] = useState(false)
  useLayoutEffect(() => after(SHORT, () => setIsLate(true)), [])
  return (
    isLate && (
      <section aria-label="Opening" aria-busy="true">
        {shapeOf(address)}
      </section>
    )
  )
}
