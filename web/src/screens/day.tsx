import type { Day, PickWords } from '../generated'
import { Heading, Label, PageLayout, Stack, Text } from '../ui'
import styles from './day.module.css'

const Pick = ({ rank, reason, item }: { rank: number } & PickWords) => (
  <li className={styles.Pick}>
    <Text className={styles.Muted}>{rank}</Text>
    <Text className={styles.Muted}>{reason}</Text>
    <Stack gap="condensed" className={styles.Item}>
      <Text weight="semibold">{item.title}</Text>
      {item.next && <Text>→ {item.next}</Text>}
      <Stack direction="horizontal" gap="condensed" wrap="wrap" align="center">
        {[...item.facts, ...(item.milestone ? [item.milestone] : [])].map((fact) => (
          <Text key={fact} size="small" className={styles.Muted}>
            {fact}
          </Text>
        ))}
        {item.flags.map((flag) => (
          <Label key={flag}>{flag}</Label>
        ))}
      </Stack>
    </Stack>
  </li>
)

const Line = ({ parts }: { parts: string[] }) =>
  parts.length > 0 && (
    <Text as="p" className={styles.Line}>
      {parts.join(' · ')}
    </Text>
  )

export const DayScreen = ({ day, words }: Day) => (
  <PageLayout containerWidth="large">
    <PageLayout.Header>
      <Heading as="h1">Day</Heading>
      <Text className={styles.Muted}>{words.date}</Text>
      <Line parts={words.limits} />
      <Line parts={words.balance ? [words.balance] : []} />
    </PageLayout.Header>
    <PageLayout.Content>
      <Heading as="h2" variant="medium" id="pick">
        Pick
      </Heading>
      {words.picks.length > 0 ? (
        <ol aria-labelledby="pick" className={styles.Picks}>
          {words.picks.map((pick, at) => (
            <Pick {...pick} key={day.pick[at]?.item.id ?? at} rank={day.pick[at]?.rank ?? at + 1} />
          ))}
        </ol>
      ) : (
        <Text as="p">{words.nothing}</Text>
      )}
      <Line parts={words.counts} />
      <Line parts={words.sources} />
    </PageLayout.Content>
  </PageLayout>
)
