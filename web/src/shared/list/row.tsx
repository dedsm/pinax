import type { ReactNode } from 'react'
import type { DayKind, ListRow, PageKind } from '../../generated'
import { BlockedIcon, Link, SearchIcon, Text, TextInput } from '../../ui'
import { addressOf } from '../address'
import { KindIcon } from '../kind'
import { follow } from '../opening/to'
import { At } from './at'
import styles from './list.module.css'

export const FIRST = 20

const folded = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

export function narrowedIn<Group extends { rows: { title: string }[] }>(groups: Group[], words: string): Group[] {
  const each = folded(words).split(/\s+/).filter(Boolean)
  const holds = ({ title }: { title: string }) => each.every((word) => folded(title).includes(word))
  return groups.map((group) => ({ ...group, rows: group.rows.filter(holds) })).filter(({ rows }) => rows.length > 0)
}

interface NarrowProps {
  label: string
  words: string
  type: (words: string) => void
}

export const Narrow = ({ label, words, type }: NarrowProps) => (
  <TextInput
    aria-label={label}
    placeholder={label}
    leadingVisual={SearchIcon}
    value={words}
    onChange={(event) => type(event.target.value)}
    className={styles.Narrow}
  />
)

interface RowProps extends Omit<ListRow, 'change' | 'kind'> {
  kind: PageKind | DayKind
  titled?: string
}

const Opens = ({ path, children }: Pick<ListRow, 'path'> & { children: ReactNode }) =>
  path === null ? (
    <div className={styles.Link}>{children}</div>
  ) : (
    <Link href={addressOf(path)} onClick={follow} className={styles.Link}>
      {children}
    </Link>
  )

export const Row = ({ title, path, kind, blocked, line, at, titled }: RowProps) => (
  <Opens path={path}>
    <span className={styles.Tile}>
      <KindIcon kind={kind} />
    </span>
    <span className={styles.Said}>
      <Text id={titled} weight="semibold" className={styles.Line}>
        {title}
      </Text>{' '}
      <span className={styles.Under}>
        {blocked !== null && (
          <Text size="medium" weight="semibold" className={styles.Blocked}>
            <BlockedIcon /> {blocked}
          </Text>
        )}{' '}
        {line !== null && (
          <Text size="medium" className={`${styles.Line} ${styles.Muted}`}>
            {line}
          </Text>
        )}
      </span>
    </span>{' '}
    {at !== null && <At {...at} />}
  </Opens>
)
