import { type ReactNode, useCallback, useEffect, useState, useSyncExternalStore } from 'react'
import { INBOX, WHAT_CHANGED, listAt, pathAt } from '../address'
import { askToCapture } from '../changing'
import type { PageNamed, SideWords } from '../generated'
import type { Visit } from '../opening'
import { onSide, sideSeen } from '../side'
import { isTyped } from '../typed'
import {
  Button,
  Dialog,
  IconButton,
  Link,
  PlusIcon,
  SearchIcon,
  SidebarCollapseIcon,
  SidebarExpandIcon,
  Text,
} from '../ui'
import { isWide, onSize } from '../window'
import { FindScreen } from './find'
import { Finding } from './finding'
import styles from './frame.module.css'
import { SessionsMenu } from './sessions'
import { type Listed, SideBar, showSide } from './side'
import { follow } from './to'

const inTree = (work: SideWords['work'], at: string): boolean =>
  work.some(({ page, under }) => page?.path === at || inTree(under, at))

function marked(visit: Visit, at: string, words: SideWords): Listed | null {
  if (visit.address === '/') return 'today'
  if (visit.address === WHAT_CHANGED) return 'changed'
  if (visit.address === INBOX) return 'inbox'
  const list = words.lists.find((entry) => entry.list === listAt(visit.address))
  if (list) return list.list
  const opened = visit.now
  if (typeof opened !== 'object' || opened === null) return null
  if ('task' in opened) return 'tasks'
  if (!('page' in opened) || inTree(words.work, at)) return null
  return opened.page.list
}

function holdsSheets(visit: Visit | undefined) {
  if (!visit) return false
  const { now } = visit
  if (now === null) return true
  return typeof now !== 'object' || !('page' in now) || 'sheet' in now.page.laid
}

const isShut = (visit: Visit | undefined) => typeof visit?.now === 'object' && visit.now !== null && 'shut' in visit.now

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

const TAKES_KEYS = '[role=dialog], [role=menu]'

function isToCapture(event: KeyboardEvent) {
  const { key, ctrlKey, altKey, metaKey, isComposing } = event
  if (key !== 'n' || ctrlKey || altKey || metaKey || isComposing || isTyped(event)) return false
  return document.querySelector(TAKES_KEYS) === null
}

function onKeyToCapture(capture: () => void) {
  const pressed = (event: KeyboardEvent) => {
    if (!isToCapture(event)) return
    event.preventDefault()
    event.stopPropagation()
    capture()
  }
  document.addEventListener('keydown', pressed, true)
  return () => document.removeEventListener('keydown', pressed, true)
}

function pageIn(visit: Visit | undefined): PageNamed | null {
  const now = visit?.now
  if (!visit || typeof now !== 'object' || now === null || !('page' in now) || !now.page.takes_notes) return null
  return { path: pathAt(visit.address), title: now.page.picked }
}

interface FrameProps {
  visit: Visit | undefined
  besideSession: boolean
  children: ReactNode
}

export function Frame({ visit, besideSession, children }: FrameProps) {
  const { words, kept } = useSyncExternalStore(onSide, sideSeen)
  const wide = useSyncExternalStore(onSize, isWide)
  const [open, setOpen] = useState(false)
  const address = visit?.address ?? ''
  const [finding, setFinding] = useState(false)
  const served = words !== null
  const find = useCallback(() => {
    setOpen(false)
    setFinding(true)
  }, [])
  useEffect(() => (served ? onKeyToFind(find) : undefined), [served, find])
  const capture = useCallback(
    (text: string) => {
      setOpen(false)
      setFinding(false)
      askToCapture(text, pageIn(visit))
    },
    [visit],
  )
  useEffect(() => (served ? onKeyToCapture(() => capture('')) : undefined), [served, capture])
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
          <div className={styles.Last}>
            <SessionsMenu />
            {words && (
              <Button leadingVisual={PlusIcon} aria-keyshortcuts="n" onClick={() => capture('')}>
                Capture
              </Button>
            )}
          </div>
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
      {finding && words && <FindScreen store={words} close={() => setFinding(false)} capture={capture} />}
    </div>
  )
}
