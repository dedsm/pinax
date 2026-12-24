import { type ReactNode, useState, useSyncExternalStore } from 'react'
import { listAt, pathAt } from '../address'
import type { ListName, SideWords } from '../generated'
import type { Visit } from '../opening'
import { onSide, sideSeen } from '../side'
import { Dialog, IconButton, Link, SidebarCollapseIcon, SidebarExpandIcon, Text } from '../ui'
import styles from './frame.module.css'
import { SideBar, showSide } from './side'
import { follow } from './to'

const WIDE = '(min-width: 1280px)'

const isWide = () => matchMedia(WIDE).matches

function onWidth(tell: () => void) {
  const wide = matchMedia(WIDE)
  wide.addEventListener('change', tell)
  return () => wide.removeEventListener('change', tell)
}

const inTree = (work: SideWords['work'], at: string): boolean =>
  work.some(({ page, under }) => page?.path === at || inTree(under, at))

function marked(visit: Visit, at: string, words: SideWords): ListName | 'today' | null {
  if (visit.address === '/') return 'today'
  const list = words.lists.find((entry) => entry.list === listAt(visit.address))
  if (list) return list.list
  const opened = visit.now
  if (typeof opened !== 'object' || opened === null || !('page' in opened) || inTree(words.work, at)) return null
  return opened.page.list
}

interface FrameProps {
  visit: Visit | undefined
  besideSession: boolean
  children: ReactNode
}

export function Frame({ visit, besideSession, children }: FrameProps) {
  const { words, kept } = useSyncExternalStore(onSide, sideSeen)
  const wide = useSyncExternalStore(onWidth, isWide)
  const [open, setOpen] = useState(false)
  const address = visit?.address ?? ''
  const [openedAt, setOpenedAt] = useState(address)
  if (openedAt !== address) {
    setOpenedAt(address)
    setOpen(false)
  }
  const at = pathAt(address)
  const tucked = !wide || besideSession
  const beside = !tucked && kept.shown
  const over = tucked && open
  const shown = beside || over
  const side = words && visit && (
    <SideBar
      words={words}
      at={at}
      list={marked(visit, at, words)}
      unfolded={kept.unfolded}
      leave={() => setOpen(false)}
    />
  )
  const toggle = () => {
    if (tucked) setOpen(!over)
    else showSide(!kept.shown)
  }
  return (
    <div className={styles.Frame}>
      <header className={styles.Top}>
        {words && (
          <IconButton
            aria-label="Side bar"
            aria-expanded={shown}
            icon={shown ? SidebarExpandIcon : SidebarCollapseIcon}
            variant="invisible"
            onClick={toggle}
          />
        )}
        <nav aria-label="Home" className={words ? undefined : styles.First}>
          <Link href="/" onClick={follow} className={styles.Home}>
            <Text weight="semibold">Pinax</Text>
          </Link>
        </nav>
      </header>
      <div className={styles.Body}>
        {beside && side && <div className={styles.Side}>{side}</div>}
        <div className={`${styles.Main} ${listAt(address) === null ? '' : styles.Ground}`}>{children}</div>
      </div>
      {over && side && (
        <Dialog title="Side bar" position={{ narrow: 'left', regular: 'left' }} onClose={() => setOpen(false)}>
          {side}
        </Dialog>
      )}
    </div>
  )
}
