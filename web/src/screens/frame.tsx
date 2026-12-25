import { type ReactNode, useCallback, useEffect, useState, useSyncExternalStore } from 'react'
import { listAt, pathAt } from '../address'
import type { ListName, SideWords } from '../generated'
import type { Visit } from '../opening'
import { onSide, sideSeen } from '../side'
import { Button, Dialog, IconButton, Link, SearchIcon, SidebarCollapseIcon, SidebarExpandIcon, Text } from '../ui'
import { FindScreen } from './find'
import { Finding } from './finding'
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

function holdsSheets(visit: Visit | undefined) {
  if (!visit) return false
  const { now } = visit
  if (now === null) return true
  return typeof now !== 'object' || !('page' in now) || 'sheet' in now.page.laid
}

const isShut = (visit: Visit | undefined) => typeof visit?.now === 'object' && visit.now !== null && 'shut' in visit.now

const TYPED_IN = 'input, textarea, select, [contenteditable]'

const isTyped = ({ target }: KeyboardEvent) => target instanceof Element && target.closest(TYPED_IN) !== null

function isToFind(event: KeyboardEvent) {
  const { key, ctrlKey, altKey, metaKey, shiftKey } = event
  if (altKey || metaKey || event.isComposing || isTyped(event)) return false
  return ctrlKey ? key.toLowerCase() === 'k' && !shiftKey : key === '/'
}

function onKeyToFind(find: () => void) {
  const pressed = (event: KeyboardEvent) => {
    if (!isToFind(event)) return
    event.preventDefault()
    find()
  }
  document.addEventListener('keydown', pressed)
  return () => document.removeEventListener('keydown', pressed)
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
  const [finding, setFinding] = useState(false)
  const served = words !== null
  const find = useCallback(() => {
    setOpen(false)
    setFinding(true)
  }, [])
  useEffect(() => (served ? onKeyToFind(find) : undefined), [served, find])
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
  const barred = served || !isShut(visit)
  return (
    <div className={styles.Frame}>
      {barred && (
        <header className={styles.Top}>
          <div className={styles.First}>
            {words && (
              <IconButton
                aria-label="Side bar"
                aria-expanded={shown}
                icon={shown ? SidebarExpandIcon : SidebarCollapseIcon}
                variant="invisible"
                onClick={toggle}
              />
            )}
            <nav aria-label="Home" className={words ? undefined : styles.Alone}>
              <Link href="/" onClick={follow} className={styles.Home}>
                <Text weight="semibold">Pinax</Text>
              </Link>
            </nav>
          </div>
          {words && (
            <Button
              leadingVisual={SearchIcon}
              aria-keyshortcuts="/ Control+K"
              trailingVisual={<kbd className={styles.Key}>/</kbd>}
              alignContent="start"
              labelWrap={false}
              className={styles.Find}
              onClick={find}
            >
              <Text weight="normal">Find a page</Text>
            </Button>
          )}
        </header>
      )}
      <div className={styles.Body}>
        {beside && side && <div className={styles.Side}>{side}</div>}
        <div className={`${barred ? styles.Main : styles.Whole} ${holdsSheets(visit) ? styles.Ground : ''}`}>
          <Finding value={served ? find : null}>{children}</Finding>
        </div>
      </div>
      {over && side && (
        <Dialog title="Side bar" position={{ narrow: 'left', regular: 'left' }} onClose={() => setOpen(false)}>
          {side}
        </Dialog>
      )}
      {finding && words && <FindScreen store={words} close={() => setFinding(false)} />}
    </div>
  )
}
