import { useEffect, useState } from 'react'
import { Banner, Button, CopyIcon, SyncIcon } from '../../ui'
import { isEasy } from './asks'
import { Muted } from './card'
import styles from './start.module.css'
import type { Typing } from './steps'
import { Typed } from './typed'

const NOT_THE_SAME = 'This is not the same as the first.'

const EASY =
  'Whoever gets the online copy of your brain can try passwords on their own computer, without end, and you would not know. A better password later does not protect a copy they already have. Six words from Pinax are much safer.'

export function useWeighed({ isOwn, words, first, again }: Typing) {
  const [left, setLeft] = useState('')
  const [isAsked, setAsked] = useState(false)
  const [weighed, setWeighed] = useState<{ password: string; isEasy: boolean } | null>(null)
  const isTwice = first !== '' && first === again
  const isWhole = isTwice || (first !== '' && left === first)
  const verdict = isWhole && weighed?.password === first ? weighed : null
  useEffect(() => {
    if (!isWhole) return
    let isGone = false
    void isEasy(first)
      .then((easy) => isGone || setWeighed({ password: first, isEasy: easy }))
      .catch(() => {})
    return () => {
      isGone = true
    }
  }, [isWhole, first])
  const taken = async () => {
    if (!isOwn) return words
    setAsked(true)
    if (!isTwice) return null
    if (verdict) return first
    const easy = await isEasy(first)
    setWeighed({ password: first, isEasy: easy })
    return easy ? null : first
  }
  return { isAsked, verdict, leaves: () => setLeft(first), taken }
}

interface PasswordProps {
  typing: Typing
  type: (typed: Partial<Typing>) => void
  weighed: ReturnType<typeof useWeighed>
  others: () => void
  isBusy: boolean
}

const SixWords = ({ words }: { words: string }) => (
  <ol aria-label="Six words" className={styles.Words}>
    {words
      .split(' ')
      .filter(Boolean)
      .map((word, at) => (
        <li key={at}>{word}</li>
      ))}
  </ol>
)

function OwnPassword({ typing: { first, again }, type, weighed }: Omit<PasswordProps, 'others' | 'isBusy'>) {
  const { isAsked, verdict, leaves } = weighed
  return (
    <>
      <div className={styles.Pair}>
        <Typed
          isNew
          label="Password"
          shows="Show the password"
          hides="Hide the password"
          value={first}
          wrong={isAsked && first === '' ? 'Type a password.' : null}
          change={(value) => type({ first: value })}
          isLeft={leaves}
        />
        <Typed
          isNew
          label="The same again"
          shows="Show what you typed again"
          hides="Hide what you typed again"
          value={again}
          wrong={isAsked && first !== '' && again !== first ? NOT_THE_SAME : null}
          change={(value) => type({ again: value })}
        />
      </div>
      <div aria-live="polite" className={styles.Told}>
        {verdict?.isEasy === true && (
          <Banner variant="warning" title="This password is easy to guess" description={EASY} />
        )}
        {verdict?.isEasy === false && <Muted size="large">This one is hard to guess. Use it for nothing else.</Muted>}
      </div>
    </>
  )
}

export function Password({ typing, type, weighed, others, isBusy }: PasswordProps) {
  const { isOwn, words } = typing
  return (
    <>
      {isOwn ? <OwnPassword typing={typing} type={type} weighed={weighed} /> : <SixWords words={words} />}
      <div className={styles.Buttons}>
        {!isOwn && (
          <Button leadingVisual={CopyIcon} onClick={() => void navigator.clipboard.writeText(words)}>
            Copy
          </Button>
        )}
        {!isOwn && (
          <Button leadingVisual={SyncIcon} onClick={others} disabled={isBusy}>
            Other words
          </Button>
        )}
        <Button variant="invisible" className={styles.Turns} onClick={() => type({ isOwn: !isOwn })}>
          {isOwn ? 'Use six words from Pinax' : 'Use one of my own'}
        </Button>
      </div>
    </>
  )
}
