import { type ReactNode, useId } from 'react'
import type { Beside, Linked, PageScreen as PageShown, Titled } from '../generated'
import { Heading, PageLayout, Stack, Text } from '../ui'
import styles from './page.module.css'
import { Pieces } from './pieces'
import { To } from './to'

function Listed({ title, children }: { title: string; children: ReactNode[] }) {
  const named = useId()
  if (children.length === 0) return null
  return (
    <section>
      <Heading as="h2" variant="small" id={named}>
        {title}
      </Heading>
      <ul aria-labelledby={named} className={styles.List}>
        {children.map((child, at) => (
          <li key={at} className={styles.Listed}>
            {child}
          </li>
        ))}
      </ul>
    </section>
  )
}

const PageLink = ({ path, title }: Titled) => <To path={path}>{title}</To>

const LinkedFrom = ({ from, fields, lines }: Linked) => (
  <Stack gap="none">
    <PageLink {...from} />
    {fields.map((field) => (
      <Text key={field} size="small" weight="semibold">
        {field}
      </Text>
    ))}
    {lines.map((line, at) => (
      <Text key={at} size="small" className={styles.Muted}>
        {line}
      </Text>
    ))}
  </Stack>
)

const BesidePage = ({ linked, above, log }: Beside) => (
  <Stack gap="normal">
    <Listed title="Above">
      {above.map((page) => (
        <PageLink {...page} key={page.path} />
      ))}
    </Listed>
    <Listed title="Linked from">
      {linked.map((page) => (
        <LinkedFrom {...page} key={page.from.path} />
      ))}
    </Listed>
    <Listed title="Log">
      {log.map((line, at) => (
        <Text size="small" key={at}>
          <Pieces of={line} />
        </Text>
      ))}
    </Listed>
  </Stack>
)

const isBare = ({ linked, above, log }: Beside) => linked.length + above.length + log.length === 0

export const PageScreen = ({ title, fields, body, beside }: PageShown) => (
  <PageLayout containerWidth="xlarge" className={styles.Page}>
    <PageLayout.Header>
      <nav aria-label="Pinax">
        <To path="">Day</To>
      </nav>
      <Heading as="h1">{title}</Heading>
    </PageLayout.Header>
    <PageLayout.Content>
      {fields.length > 0 && (
        <dl className={styles.Fields}>
          {fields.flatMap(({ name, value }) => [
            <dt key={name} className={styles.Muted}>
              {name}
            </dt>,
            <dd key={`${name}:`} className={styles.Value}>
              <Pieces of={value} />
            </dd>,
          ])}
        </dl>
      )}
      <Pieces of={body} />
    </PageLayout.Content>
    {!isBare(beside) && (
      <PageLayout.Pane aria-label="Beside the page" divider="line">
        <BesidePage {...beside} />
      </PageLayout.Pane>
    )}
  </PageLayout>
)
