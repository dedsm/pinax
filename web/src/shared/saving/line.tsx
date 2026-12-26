import { useEffect, useLayoutEffect, useSyncExternalStore } from 'react'
import { Banner } from '../../ui'
import { addressOf } from '../address'
import { addressNow, go } from '../opening/opening'
import { To } from '../opening/to'
import { Why, Words } from '../text/said'
import { isTyped } from '../typed'
import styles from './line.module.css'
import { type Line, dismiss, isAsked, isStill, onSaving, returnToPlace, savingSeen, undo } from './saving'

function Said({ line }: { line: Line }) {
  const { made, task, title, said, detail, shows, opens, undo: id } = line
  return (
    <Banner
      variant={made ? 'success' : 'critical'}
      layout="compact"
      actionsLayout="inline"
      title={title ?? undefined}
      description={made ? undefined : <Why said={said} detail={detail} />}
      primaryAction={id !== null && <Banner.PrimaryAction onClick={undo}>Undo</Banner.PrimaryAction>}
      secondaryAction={
        shows !== null &&
        addressNow() !== shows.address && (
          <Banner.SecondaryAction onClick={() => go(shows.address)}>{shows.name}</Banner.SecondaryAction>
        )
      }
      onDismiss={dismiss}
    >
      {made && (
        <Banner.Title>
          <span className={styles.Says}>
            {opens !== null && <To path={opens}>{said}</To>}
            {opens === null && (task === null ? <Words text={said} /> : said)}
          </span>
        </Banner.Title>
      )}
    </Banner>
  )
}

function onKeyToUndo(event: globalThis.KeyboardEvent) {
  const { key, ctrlKey, metaKey, altKey, shiftKey } = event
  if (key.toLowerCase() !== 'z' || !(ctrlKey || metaKey) || altKey || shiftKey || isTyped(event)) return
  event.preventDefault()
  undo()
}

export function ChangeLine({ opened, shuts }: { opened: number; shuts: number }) {
  const { line, saving: isWaiting, asked, settled } = useSyncExternalStore(onSaving, savingSeen)
  useEffect(() => {
    document.addEventListener('keydown', onKeyToUndo)
    return () => document.removeEventListener('keydown', onKeyToUndo)
  }, [])
  useLayoutEffect(returnToPlace, [line, settled])
  const saving = isWaiting && !isAsked(asked, shuts)
  const isBeside = line !== null && line.draft !== null && addressNow() === addressOf(line.draft.path)
  const isShown = line !== null && !isBeside && isStill(line, { opened, shuts })
  return (
    <div aria-live="polite" className={saving || isShown ? styles.Foot : undefined}>
      {(saving || isShown) && (
        <div className={styles.Line} data-line>
          {saving ? <Banner layout="compact" title="Saving…" /> : line && <Said line={line} />}
        </div>
      )}
    </div>
  )
}
