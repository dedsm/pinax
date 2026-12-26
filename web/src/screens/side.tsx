import { type FocusEvent, type MouseEvent, type ReactNode, useRef, useState } from 'react'
import { INBOX, WHAT_CHANGED, listAddress } from '../address'
import type { Branch, DayKind, ListName, PageKind, SideWords } from '../generated'
import { addressOf, go } from '../opening'
import { keep, keepUnfolded } from '../side'
import {
  BellIcon,
  ChecklistIcon,
  CommentDiscussionIcon,
  FileIcon,
  GoalIcon,
  Heading,
  InboxIcon,
  IterationsIcon,
  Link,
  LogIcon,
  MilestoneIcon,
  NavList,
  OrganizationIcon,
  PersonIcon,
  ProjectIcon,
  RocketIcon,
  StackIcon,
  SunIcon,
  Text,
  Tooltip,
  TreeView,
} from '../ui'
import { follow } from './to'
import styles from './side.module.css'

const ICONS: Record<ListName, ReactNode> = {
  goals: <GoalIcon />,
  projects: <ProjectIcon />,
  tasks: <ChecklistIcon />,
  areas: <IterationsIcon />,
  people: <PersonIcon />,
  meetings: <CommentDiscussionIcon />,
  reviews: <LogIcon />,
  other: <FileIcon />,
}

export const KINDS: Record<PageKind | DayKind, typeof FileIcon> = {
  goal: GoalIcon,
  initiative: RocketIcon,
  project: ProjectIcon,
  area: IterationsIcon,
  person: PersonIcon,
  meeting: CommentDiscussionIcon,
  organisation: OrganizationIcon,
  event: FileIcon,
  map: FileIcon,
  review: LogIcon,
  page: FileIcon,
  task: ChecklistIcon,
  milestone: MilestoneIcon,
}

export function KindIcon({ kind, ...shown }: { kind: PageKind | DayKind; size?: number; 'aria-label'?: string }) {
  const Icon = KINDS[kind]
  return <Icon {...shown} />
}

const holds = ({ page, under }: Branch, at: string): boolean => page?.path === at || under.some((one) => holds(one, at))

function isCut(row: Element) {
  const held = row.querySelector('[data-title]')?.parentElement
  return held ? held.scrollWidth > held.clientWidth : false
}

interface TreeProps {
  work: Branch[]
  at: string
  unfolded: Record<string, boolean>
  leave: () => void
}

function Work({ work, at, unfolded, leave }: TreeProps) {
  const [folds, setFolds] = useState<{ at: string; folded: ReadonlySet<string> }>({ at, folded: new Set() })
  if (folds.at !== at) setFolds({ at, folded: new Set() })
  const { folded } = folds
  const [told, setTold] = useState<{ id: string; title: string } | null>(null)
  const whole = useRef<HTMLSpanElement>(null)
  const quiet = () => setTold(null)
  const tellOf = ({ id, title, page }: Branch, row: Element) => {
    if (told?.id !== id) setTold(page && isCut(row) ? { id, title } : null)
  }
  const branch = (one: Branch) => {
    const way = one.under.some((under) => holds(under, at))
    const expanded = !folded.has(one.id) && (way || (unfolded[one.id] ?? one.unfolded))
    const fold = (open: boolean) => {
      const next = new Set(folded)
      if (open) next.delete(one.id)
      else next.add(one.id)
      setFolds({ at, folded: next })
      keepUnfolded(one.id, open)
    }
    const path = one.page?.path ?? null
    const select = (to: string) => {
      leave()
      go(addressOf(to))
    }
    return (
      <TreeView.Item
        key={one.id}
        id={one.id}
        current={path === at}
        expanded={expanded}
        onExpandedChange={fold}
        onSelect={path === null ? undefined : () => select(path)}
        onMouseOver={(event: MouseEvent) => {
          event.stopPropagation()
          tellOf(one, event.currentTarget)
        }}
        onMouseLeave={({ relatedTarget }: MouseEvent) => {
          if (!(relatedTarget instanceof Node && whole.current?.contains(relatedTarget))) quiet()
        }}
        onFocusCapture={({ target, currentTarget }: FocusEvent) => {
          if (target === currentTarget && target.matches(':focus-visible')) tellOf(one, currentTarget)
        }}
        onBlurCapture={quiet}
      >
        <TreeView.LeadingVisual>{one.page ? <KindIcon kind={one.page.kind} /> : <StackIcon />}</TreeView.LeadingVisual>
        <span data-title>
          {told?.id === one.id && path !== null ? (
            <Tooltip.Trigger as={Link} href={addressOf(path)} tabIndex={-1} className={styles.Told}>
              {one.title}
            </Tooltip.Trigger>
          ) : (
            one.title
          )}
        </span>
        {one.under.length > 0 && <TreeView.SubTree>{one.under.map(branch)}</TreeView.SubTree>}
      </TreeView.Item>
    )
  }
  return (
    <Tooltip.Root type="label" open={told !== null} onOpenChange={({ open }) => !open && quiet()}>
      <TreeView aria-label="Your work">{work.map(branch)}</TreeView>
      <Tooltip.Popup ref={whole} direction="se">
        {told?.title}
      </Tooltip.Popup>
    </Tooltip.Root>
  )
}

export type Listed = ListName | 'today' | 'changed' | 'inbox'

export interface SideProps {
  words: SideWords
  at: string
  list: Listed | null
  unfolded: Record<string, boolean>
  leave: () => void
}

export function SideBar({ words, at, list, unfolded, leave }: SideProps) {
  const open = (event: MouseEvent<HTMLAnchorElement>) => {
    leave()
    follow(event)
  }
  return (
    <div className={styles.Side}>
      <NavList aria-label="Lists">
        <NavList.Item href="/" onClick={open} aria-current={list === 'today' ? 'page' : undefined}>
          <NavList.LeadingVisual>
            <SunIcon />
          </NavList.LeadingVisual>
          {words.today}
        </NavList.Item>
        {words.changed && (
          <NavList.Item href={WHAT_CHANGED} onClick={open} aria-current={list === 'changed' ? 'page' : undefined}>
            <NavList.LeadingVisual>
              <BellIcon />
            </NavList.LeadingVisual>
            {words.changed.name}
            {Boolean(words.changed.count) && (
              <NavList.TrailingVisual className={styles.News}>{` ${words.changed.count}`}</NavList.TrailingVisual>
            )}
          </NavList.Item>
        )}
        <NavList.Item href={INBOX} onClick={open} aria-current={list === 'inbox' ? 'page' : undefined}>
          <NavList.LeadingVisual>
            <InboxIcon />
          </NavList.LeadingVisual>
          {words.inbox.name}
          {Boolean(words.inbox.count) && (
            <NavList.TrailingVisual className={styles.News}>{` ${words.inbox.count}`}</NavList.TrailingVisual>
          )}
        </NavList.Item>
        <NavList.Divider className={styles.Divider} />
        {words.lists.map((entry) => (
          <NavList.Item
            key={entry.list}
            href={listAddress(entry.list)}
            onClick={open}
            aria-current={list === entry.list ? 'page' : undefined}
          >
            <NavList.LeadingVisual>{ICONS[entry.list]}</NavList.LeadingVisual>
            {entry.name}
            {entry.count !== null && <NavList.TrailingVisual>{` ${entry.count}`}</NavList.TrailingVisual>}
          </NavList.Item>
        ))}
      </NavList>
      {words.work.length > 0 && (
        <section className={styles.Work}>
          <Heading as="h2" variant="small" className={styles.Heading}>
            <Text size="small">{words.heading}</Text>
          </Heading>
          <Work work={words.work} at={at} unfolded={unfolded} leave={leave} />
        </section>
      )}
    </div>
  )
}

export const showSide = (shown: boolean) => keep({ shown })
