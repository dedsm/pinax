import { type ReactNode, useId, useSyncExternalStore } from 'react'
import type { Above, Beside, Linked, Mark, PageScreen as PageShown, Plain, Titled } from '../generated'
import { keysOf } from '../keys'
import { onSessions, sessionsSeen } from '../sessions'
import { Heading, PageLayout, Stack, Text } from '../ui'
import { Marked } from './mark'
import styles from './page.module.css'
import { Pieces } from './pieces'
import { SheetPage } from './sheet'
import { To } from './to'

interface ListedProps<T> {
  title: string
  of: T[]
  children: (one: T) => ReactNode
}

function Listed<T extends { mark: Mark | null }>({ title, of, children }: ListedProps<T>) {
  const named = useId()
  if (of.length === 0) return null
  const keys = keysOf(of)
  return (
    <section>
      <Heading as="h2" variant="small" id={named}>
        {title}
      </Heading>
      <ul aria-labelledby={named} className={styles.List}>
        {of.map((one, at) => (
          <li key={keys[at]} className={styles.Listed}>
            {children(one)}
          </li>
        ))}
      </ul>
    </section>
  )
}

const PageLink = ({ path, title }: Titled) => <To path={path}>{title}</To>

const AbovePage = ({ page, mark }: Above) => (
  <Marked mark={mark} page={page.path}>
    <PageLink {...page} />
  </Marked>
)

const LinkedFrom = ({ from, fields, lines, mark }: Linked) => (
  <Marked mark={mark} page={from.path}>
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
  </Marked>
)

const BesidePage = ({ linked, above, log }: Beside) => (
  <Stack gap="normal">
    <Listed title="Above" of={above}>
      {(page) => <AbovePage {...page} />}
    </Listed>
    <Listed title="Linked from" of={linked}>
      {(page) => <LinkedFrom {...page} />}
    </Listed>
    <Listed title="Log" of={log}>
      {({ line, mark }) => (
        <Marked mark={mark}>
          <Text size="small">
            <Pieces of={line} />
          </Text>
        </Marked>
      )}
    </Listed>
  </Stack>
)

const isBare = ({ linked, above, log }: Beside) => linked.length + above.length + log.length === 0

function PlainPage({ title, retitled, plain }: Pick<PageShown, 'title' | 'retitled'> & { plain: Plain }) {
  const { fields, body, beside } = plain
  const narrowed = useSyncExternalStore(onSessions, sessionsSeen).shown !== null
  return (
    <PageLayout containerWidth="xlarge" className={styles.Page}>
      <PageLayout.Header>
        <nav aria-label="Pinax">
          <To path="">Day</To>
        </nav>
        <Marked mark={retitled}>
          <Heading as="h1">{title}</Heading>
        </Marked>
      </PageLayout.Header>
      <PageLayout.Content>
        {fields.length > 0 && (
          <dl className={styles.Fields}>
            {fields.flatMap(({ name, value, mark }) => [
              <dt key={name} className={styles.Muted}>
                {name}
              </dt>,
              <dd key={`${name}:`} className={styles.Value}>
                <Marked mark={mark}>
                  <Pieces of={value} />
                </Marked>
              </dd>,
            ])}
          </dl>
        )}
        <Pieces of={body} />
        {!isBare(beside) && narrowed && (
          <section aria-label="Beside the page" className={styles.Under}>
            <BesidePage {...beside} />
          </section>
        )}
      </PageLayout.Content>
      {!isBare(beside) && !narrowed && (
        <PageLayout.Pane aria-label="Beside the page" divider="line">
          <BesidePage {...beside} />
        </PageLayout.Pane>
      )}
    </PageLayout>
  )
}

export const PageScreen = ({ title, retitled, laid }: PageShown) =>
  'sheet' in laid ? (
    <SheetPage title={title} retitled={retitled} sheet={laid.sheet} />
  ) : (
    <PlainPage title={title} retitled={retitled} plain={laid.plain} />
  )
