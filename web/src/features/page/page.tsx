import { type ReactNode, useContext, useId } from 'react'
import type { Above, Beside, Linked, Mark, PageScreen as PageShown, Plain, Titled } from '../../generated'
import { keysOf } from '../../shared/keys'
import { To } from '../../shared/opening/to'
import { BesideASession } from '../../shared/sheet/sheet'
import { Marked, NEW, OfAPage } from '../../shared/text/mark'
import { Pieces } from '../../shared/text/pieces'
import { Heading, PageLayout, Stack, Text } from '../../ui'
import { NotStarted, PageSessions, SessionsOff, useWhyOff } from '../sessions'
import styles from './page.module.css'
import { SheetPage } from './sheet'

export const ABOVE = 'Above'
export const LINKED = 'Linked from'
export const LOG = 'Log'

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

const BesidePage = ({ linked, above, log, off }: Beside & { off: string | null }) => (
  <Stack gap="normal">
    <Listed title={ABOVE} of={above}>
      {(page) => <AbovePage {...page} />}
    </Listed>
    <Listed title={LINKED} of={linked}>
      {(page) => <LinkedFrom {...page} />}
    </Listed>
    <Listed title={LOG} of={log}>
      {({ line, mark }) => (
        <Marked mark={mark} added={NEW}>
          <Text size="small">
            <Pieces of={line} />
          </Text>
        </Marked>
      )}
    </Listed>
    {off !== null && <SessionsOff why={off} />}
  </Stack>
)

const isBare = ({ linked, above, log }: Beside) => linked.length + above.length + log.length === 0

export const hasPane = (beside: Beside, off: string | null) => !isBare(beside) || off !== null

interface PlainPageProps extends Pick<PageShown, 'title' | 'retitled'> {
  address: string
  plain: Plain
}

function PlainPage({ address, title, retitled, plain }: PlainPageProps) {
  const { fields, body, beside } = plain
  const narrowed = useContext(BesideASession)
  const off = useWhyOff()
  const pane = hasPane(beside, off) && <BesidePage {...beside} off={off} />
  return (
    <main className={styles.Page}>
      <PageLayout containerWidth="xlarge">
        <PageLayout.Header>
          <nav aria-label="Pinax">
            <To path="">Day</To>
          </nav>
          <div className={styles.Named}>
            <div className={styles.Title}>
              <Marked mark={retitled}>
                <Heading as="h1">{title}</Heading>
              </Marked>
            </div>
            <div className={styles.Session}>
              <PageSessions address={address} />
            </div>
          </div>
          <NotStarted address={address} />
        </PageLayout.Header>
        <PageLayout.Content as="div">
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
          {narrowed && pane && (
            <section aria-label="Beside the page" className={styles.Under}>
              {pane}
            </section>
          )}
        </PageLayout.Content>
        {!narrowed && pane && (
          <PageLayout.Pane aria-label="Beside the page" divider="line">
            {pane}
          </PageLayout.Pane>
        )}
      </PageLayout>
    </main>
  )
}

export const PageScreen = ({ address, title, retitled, laid, is_page }: PageShown & { address: string }) => (
  <OfAPage value={is_page}>
    {'sheet' in laid ? (
      <SheetPage address={address} title={title} retitled={retitled} sheet={laid.sheet} />
    ) : (
      <PlainPage address={address} title={title} retitled={retitled} plain={laid.plain} />
    )}
  </OfAPage>
)
