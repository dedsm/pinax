import { type ReactNode, useId, useState } from 'react'
import type { ChangedWords, PageKind } from '../../generated'
import { addressOf } from '../../shared/address'
import { KindIcon } from '../../shared/kind'
import listStyles from '../../shared/list/list.module.css'
import { follow } from '../../shared/opening/to'
import {
  Blankslate,
  Button,
  CheckCircleIcon,
  ChevronRightIcon,
  CounterLabel,
  Details,
  Heading,
  Link,
  PageLayout,
  Text,
} from '../../ui'
import styles from './changed.module.css'
import { markAllAsSeen } from './seeing'

const FIRST = 20

interface RowProps {
  title: string
  path: string
  kind: PageKind
  when: string
  children?: ReactNode
}

const Row = ({ title, path, kind, when, children }: RowProps) => (
  <li className={`${listStyles.Row} ${styles.Row}`}>
    <span className={listStyles.Tile}>
      <KindIcon kind={kind} />
    </span>
    <div className={`${listStyles.Said} ${styles.Said}`}>
      <Link href={addressOf(path)} onClick={follow} className={styles.Opens}>
        <Text weight="semibold" className={listStyles.Line}>
          {title}
        </Text>
      </Link>
      {children}
      {children && (
        <Text size="small" className={listStyles.Muted}>
          {when}
        </Text>
      )}
    </div>
    {!children && (
      <Text size="small" className={`${styles.When} ${listStyles.Muted}`}>
        {when}
      </Text>
    )}
  </li>
)

function Rows({ named, of }: { named: string; of: ReactNode[] }) {
  const [all, setAll] = useState(false)
  const shown = all ? of : of.slice(0, FIRST)
  return (
    <>
      <ul aria-labelledby={named} className={listStyles.Sheet}>
        {shown}
      </ul>
      {shown.length < of.length && (
        <Button variant="invisible" onClick={() => setAll(true)}>{`Show ${of.length - shown.length} more`}</Button>
      )}
    </>
  )
}

function NotSeen({ name, rows }: ChangedWords['unseen']) {
  const named = useId()
  return (
    <section>
      <div className={listStyles.Head}>
        <Heading as="h2" variant="small" id={named}>
          {name}
        </Heading>
        <CounterLabel>{rows.length}</CounterLabel>
      </div>
      <Rows
        named={named}
        of={rows.map(({ words, more, version: _version, ...row }) => (
          <Row {...row} key={row.path}>
            {[...words, ...(more === null ? [] : [more])].map((said) => (
              <Text size="medium" className={listStyles.Line} key={said}>
                {said}
              </Text>
            ))}
          </Row>
        ))}
      />
    </section>
  )
}

function Seen({ name, says, rows }: ChangedWords['seen']) {
  const named = useId()
  return (
    <Details className={styles.Fold}>
      <Details.Summary className={styles.Summary}>
        <ChevronRightIcon className={styles.Chevron} />
        <Heading as="h2" variant="small" id={named}>
          {name}
        </Heading>
        <CounterLabel>{rows.length}</CounterLabel>
        <Text size="small" className={listStyles.Muted}>
          {says}
        </Text>
      </Details.Summary>
      <Rows
        named={named}
        of={rows.map((row) => (
          <Row {...row} key={row.path} />
        ))}
      />
    </Details>
  )
}

export const ChangedScreen = ({ title, says, unseen, seen }: ChangedWords) => (
  <PageLayout containerWidth="large" rowGap="normal">
    <PageLayout.Header>
      <div className={styles.Head}>
        <Heading as="h1">{title}</Heading>
        {unseen.rows.length > 0 && (
          <Button leadingVisual={CheckCircleIcon} onClick={() => markAllAsSeen(unseen.rows)}>
            {unseen.all}
          </Button>
        )}
      </div>
      {says !== null && (
        <Text as="p" className={`${styles.Says} ${listStyles.Muted}`}>
          {says}
        </Text>
      )}
    </PageLayout.Header>
    <PageLayout.Content>
      {unseen.rows.length > 0 ? (
        <NotSeen {...unseen} />
      ) : (
        <Blankslate>
          <Blankslate.Visual>
            <CheckCircleIcon size={24} />
          </Blankslate.Visual>
          <Blankslate.Heading as="h2">{unseen.none}</Blankslate.Heading>
        </Blankslate>
      )}
      {seen.rows.length > 0 && <Seen {...seen} />}
    </PageLayout.Content>
  </PageLayout>
)
