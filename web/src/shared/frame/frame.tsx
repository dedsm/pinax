import {
  type ComponentType,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useState,
  useSyncExternalStore,
} from 'react'
import type { PageNamed, SideWords } from '../../generated'
import {
  Button,
  Dialog,
  DownloadIcon,
  GearIcon,
  IconButton,
  Link,
  PlusIcon,
  SearchIcon,
  SidebarCollapseIcon,
  SidebarExpandIcon,
  Text,
} from '../../ui'
import { COMPUTER, DAY, INBOX, REPORTS, WHAT_CHANGED, listAt, pathAt } from '../address'
import { Finding } from '../opening/finding'
import { ofKind } from '../opening/offers'
import { follow, followTo } from '../opening/to'
import type { Visit } from '../opening/visit'
import { BesideASession } from '../sheet/sheet'
import { isPressed, signFor, toldOf } from '../shortcuts'
import { isTyped } from '../typed'
import { isWide, onSize } from '../window'
import { type Listed, SideBar, showSide } from './bar'
import styles from './frame.module.css'
import { onSide, sideSeen } from './side'

const inTree = (work: SideWords['work'], at: string): boolean =>
  work.some(({ page, under }) => page?.path === at || inTree(under, at))

function marked(visit: Visit, at: string, words: SideWords): Listed | null {
  if (visit.address === DAY) return 'today'
  if (visit.address === WHAT_CHANGED) return 'changed'
  if (visit.address === INBOX) return 'inbox'
  const list = words.lists.find((entry) => entry.list === listAt(visit.address))
  if (list) return list.list
  if (inTree(words.work, at)) return null
  return ofKind(visit.now, ({ entry }, words) => entry?.(words)) ?? null
}

function holdsSheets(visit: Visit | undefined) {
  if (!visit) return false
  return !ofKind(visit.now, ({ isPlain }, words) => isPlain?.(words))
}

const isShut = (visit: Visit | undefined) => typeof visit?.now === 'object' && visit.now !== null && 'shut' in visit.now

const isBare = (visit: Visit | undefined) => ofKind(visit?.now ?? null, ({ isBare }, words) => isBare?.(words)) ?? false

function onKeyToFind(find: () => void) {
  const pressed = (event: KeyboardEvent) => {
    if (!isPressed('find', event) || isTyped(event)) return
    event.preventDefault()
    find()
  }
  document.addEventListener('keydown', pressed)
  return () => document.removeEventListener('keydown', pressed)
}

const TAKES_KEYS = '[role=dialog], [role=menu]'

const isToCapture = (event: KeyboardEvent) =>
  isPressed('capture', event) && !isTyped(event) && document.querySelector(TAKES_KEYS) === null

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
  const title = visit && ofKind(visit.now, ({ takesNotesAs }, words) => takesNotesAs?.(words))
  return visit && title != null ? { path: pathAt(visit.address), title } : null
}

interface FindsProps {
  store: SideWords
  close: () => void
  capture: (words: string) => void
}

interface FrameProps {
  visit: Visit | undefined
  turns: number
  isAlone: boolean
  privacy: ReactNode
  sessions: ReactNode
  hasSessions: boolean
  finds: ComponentType<FindsProps>
  captures: (text: string, about: PageNamed | null) => void
  updates: (() => void) | null
  children: ReactNode
}

export function Frame({
  visit,
  turns,
  isAlone,
  privacy,
  sessions,
  hasSessions,
  finds: Finds,
  captures,
  updates,
  children,
}: FrameProps) {
  const besideSession = useContext(BesideASession)
  const { words: held, kept } = useSyncExternalStore(onSide, sideSeen)
  const isOnItsOwn = isBare(visit)
  const words = isAlone || isOnItsOwn ? null : held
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
      captures(text, pageIn(visit))
    },
    [visit, captures],
  )
  useEffect(() => (served ? onKeyToCapture(() => capture('')) : undefined), [served, capture])
  const [openedAt, setOpenedAt] = useState(address)
  if (openedAt !== address) {
    setOpenedAt(address)
    setOpen(false)
  }
  const [turnedAt, setTurnedAt] = useState(turns)
  if (turnedAt !== turns) {
    setTurnedAt(turns)
    setOpen(false)
    setFinding(false)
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
  const barred = served || (isOnItsOwn ? hasSessions : !isShut(visit))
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
              aria-keyshortcuts={toldOf('find')}
              trailingVisual={<kbd className={styles.Key}>{signFor('find')}</kbd>}
              alignContent="start"
              labelWrap={false}
              className={styles.Find}
              onClick={find}
            >
              <Text weight="normal">Find a page</Text>
            </Button>
          )}
          <div className={styles.Last}>
            {sessions}
            {words?.newer?.updates && updates && address !== COMPUTER && (
              <Button variant="primary" leadingVisual={DownloadIcon} onClick={updates}>
                {`Update to ${words.newer.version}`}
              </Button>
            )}
            {words?.newer && !words.newer.updates && (
              <Button variant="primary" onClick={followTo(COMPUTER)}>
                {`Pinax ${words.newer.version} is out`}
              </Button>
            )}
            {words && (
              <Button leadingVisual={PlusIcon} aria-keyshortcuts={toldOf('capture')} onClick={() => capture('')}>
                Capture
              </Button>
            )}
            {privacy}
            {words && (
              <IconButton
                as="a"
                href={COMPUTER}
                aria-label="Pinax on this computer"
                aria-current={address === COMPUTER ? 'page' : address === REPORTS ? true : undefined}
                icon={GearIcon}
                variant="invisible"
                className={styles.Gear}
                onClick={followTo(COMPUTER)}
              />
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
      {finding && words && <Finds store={words} close={() => setFinding(false)} capture={capture} />}
    </div>
  )
}
