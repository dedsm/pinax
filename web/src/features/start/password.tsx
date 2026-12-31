import { useEffect, useState } from 'react'
import {
  Banner,
  Button,
  CopyIcon,
  EyeClosedIcon,
  EyeIcon,
  FormControl,
  LockIcon,
  SegmentedControl,
  SyncIcon,
  TextInput,
} from '../../ui'
import { isEasy, words as sixWords } from './asks'
import { Card, Muted, Says, Wrong } from './card'
import styles from './start.module.css'
import type { Doing, During, Typing } from './steps'

const NOT_THE_SAME = 'This is not the same as the first.'

const EASY =
  'Whoever gets the online copy of your brain can try passwords on their own computer, without end, and you would not know. A better password later does not protect a copy they already have. Six words from Pinax are much safer.'

interface TypedProps {
  label: string
  shows: string
  hides: string
  value: string
  wrong: string | null
  change: (value: string) => void
  isLeft?: () => void
}

function Typed({ label, shows, hides, value, wrong, change, isLeft }: TypedProps) {
  const [isShown, setShown] = useState(false)
  return (
    <FormControl>
      <FormControl.Label>{label}</FormControl.Label>
      <TextInput
        block
        type={isShown ? 'text' : 'password'}
        autoComplete="new-password"
        spellCheck={false}
        value={value}
        onChange={({ target }) => change(target.value)}
        onBlur={isLeft}
        trailingAction={
          <TextInput.Action
            icon={isShown ? EyeClosedIcon : EyeIcon}
            aria-label={isShown ? hides : shows}
            onClick={() => setShown(!isShown)}
          />
        }
      />
      {wrong !== null && <FormControl.Validation variant="error">{wrong}</FormControl.Validation>}
    </FormControl>
  )
}

interface ChooseProps extends Doing {
  typing: Typing
  type: (typed: Partial<Typing>) => void
  during: During
  back: () => void
  make: (password: string) => void
}

export function ChooseThePassword({ typing, type, during, back, make, isBusy, failed }: ChooseProps) {
  const { isOwn, words, first, again } = typing
  const [left, setLeft] = useState('')
  const [isAsked, setAsked] = useState(false)
  const [weighed, setWeighed] = useState<{ password: string; isEasy: boolean } | null>(null)
  const isTwice = first !== '' && first === again
  const isWhole = isTwice || (first !== '' && left === first)
  const verdict = isWhole && weighed?.password === first ? weighed : null
  useEffect(() => {
    if (!isWhole) return
    let isLeft = false
    void isEasy(first)
      .then((easy) => isLeft || setWeighed({ password: first, isEasy: easy }))
      .catch(() => {})
    return () => {
      isLeft = true
    }
  }, [isWhole, first])
  const others = () => during(async () => type({ words: await sixWords() }))
  const go = async () => {
    if (!isOwn) return make(words)
    setAsked(true)
    if (!isTwice) return
    if (verdict) return make(first)
    await during(async () => setWeighed({ password: first, isEasy: await isEasy(first) }))
  }
  return (
    <Card
      icon={<LockIcon size={24} />}
      title="Choose the password of your brain"
      back={back}
      aside="Next: your brain is ready."
      then={{ name: 'Make my brain', go: () => void go() }}
      isBusy={isBusy}
    >
      <Says>
        You are asked for it on a new computer, and after you lock your brain. <strong>Nobody can reset it:</strong>{' '}
        without it your brain stays shut there, for you too.
      </Says>
      {failed !== null && <Wrong title="Your brain could not be made" says={failed} />}
      <SegmentedControl
        aria-label="Whose password"
        className={styles.Which}
        onChange={(at) => type({ isOwn: at === 1 })}
      >
        <SegmentedControl.Button selected={!isOwn}>Six words from Pinax</SegmentedControl.Button>
        <SegmentedControl.Button selected={isOwn}>One of my own</SegmentedControl.Button>
      </SegmentedControl>
      {!isOwn && (
        <>
          <ol aria-label="Six words" className={styles.Words}>
            {words
              .split(' ')
              .filter(Boolean)
              .map((word, at) => (
                <li key={at}>{word}</li>
              ))}
          </ol>
          <div className={styles.Buttons}>
            <Button leadingVisual={CopyIcon} onClick={() => void navigator.clipboard.writeText(words)}>
              Copy
            </Button>
            <Button leadingVisual={SyncIcon} onClick={() => void others()} disabled={isBusy}>
              Other words
            </Button>
          </div>
        </>
      )}
      {isOwn && (
        <>
          <div className={styles.Pair}>
            <Typed
              label="Password"
              shows="Show the password"
              hides="Hide the password"
              value={first}
              wrong={isAsked && first === '' ? 'Type a password.' : null}
              change={(value) => type({ first: value })}
              isLeft={() => setLeft(first)}
            />
            <Typed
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
            {verdict?.isEasy === false && (
              <Muted size="large">This one is hard to guess. Use it for nothing else.</Muted>
            )}
          </div>
        </>
      )}
      <div className={styles.After}>
        <Says>
          <strong>Put it away now,</strong> where you can reach it without this computer: in a password manager (a Mac
          has one, Passwords), with the passwords of your browser, or on paper that you keep somewhere else.
        </Says>
      </div>
    </Card>
  )
}
