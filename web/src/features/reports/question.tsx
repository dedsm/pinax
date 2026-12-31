import parts from '../../shared/part/part.module.css'
import { Words } from '../../shared/text/said'
import { Banner, Heading, Text } from '../../ui'
import styles from './reports.module.css'

export const Question = ({ wrong }: { wrong: string | null }) => (
  <div className={styles.Question} aria-live="polite">
    <Heading as="h2" variant="small">
      One question
    </Heading>
    <Text as="p" className={styles.Line}>
      Should your agents write down what goes wrong with Pinax?
    </Text>
    <Text as="p" className={parts.Muted}>
      A fault, a wish, or a time they went around a feature. The reports stay in this brain, and nothing is sent. You
      can change it later behind the gear.
    </Text>
    {wrong !== null && (
      <Banner variant="warning" title="Your answer was not kept" description={<Words text={wrong} />} />
    )}
  </div>
)
