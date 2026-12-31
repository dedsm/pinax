import { type ReactNode, useEffect, useState } from 'react'
import { NO_ANSWER } from '../../shared/answer'
import { Outside } from '../../shared/text/outside'
import { Why, Words } from '../../shared/text/said'
import { Banner, Dialog, Heading, SkeletonBox, Text } from '../../ui'
import { Question, answers } from '../reports'
import { type Planned, type Synced, plans, syncs } from './asks'
import styles from './computer.module.css'

type Refused = Extract<Planned, { refused: unknown }>['refused']

type Ready = Extract<Planned, { ready: unknown }>['ready']

type Done = Extract<Synced, { synced: unknown }>['synced']

type Told = { is: 'refused' | 'halfway'; why: Refused } | { is: 'silent' }

type Stage = { is: 'plan'; plan: Ready | null } | { is: 'synced'; done: Done } | (Told & { of: 'plan' | 'sync' })

const UNKNOWN = { plan: 'What a sync changes is not known', sync: 'This may not have been done' }

const STOPPED = { refused: 'Nothing was synced', halfway: 'The sync stopped half way' }

const ASKING: Stage = { is: 'plan', plan: null }

async function planned(): Promise<Stage> {
  const said = await plans().catch(() => null)
  if (said === null) return { is: 'silent', of: 'plan' }
  return 'ready' in said ? { is: 'plan', plan: said.ready } : { is: 'refused', why: said.refused, of: 'plan' }
}

async function synced(): Promise<Stage> {
  const said = await syncs().catch(() => null)
  if (said === null) return { is: 'silent', of: 'sync' }
  if ('synced' in said) return { is: 'synced', done: said.synced }
  if ('halfway' in said) return { is: 'halfway', why: said.halfway, of: 'sync' }
  return { is: 'refused', why: said.refused, of: 'sync' }
}

const Line = ({ children }: { children: ReactNode }) => (
  <Text as="p" className={styles.Line}>
    {children}
  </Text>
)

const Titled = ({ children }: { children: string }) => (
  <Heading as="h2" variant="small">
    {children}
  </Heading>
)

const ADDRESS = /(https:\/\/\S*[^\s.,;:)])/

const Way = ({ text }: { text: string }) =>
  text.split(ADDRESS).map((part, at) =>
    at % 2 === 0 ? (
      <Words key={at} text={part} />
    ) : (
      <Outside key={at} to={part}>
        {part}
      </Outside>
    ),
  )

const PlanTold = ({ plan }: { plan: Ready | null }) => (
  <>
    {plan === null && <SkeletonBox height="4rem" />}
    {plan !== null && plan.changes.length > 0 && (
      <>
        <Line>This changes, in one commit that is sent as any other:</Line>
        <ul className={styles.List}>
          {plan.changes.map((change) => (
            <li key={change}>{change}</li>
          ))}
        </ul>
      </>
    )}
    <Line>What you wrote stays as it is. The fields at the top of a page may be put in order.</Line>
    <Banner
      variant="warning"
      title="Do you use this brain on another computer?"
      description="Update Pinax there first. An older Pinax may not be able to read what a sync changes."
    />
  </>
)

const DoneTold = ({ done: { news, to_check, besides, asks } }: { done: Done }) => (
  <>
    {news.length > 0 && (
      <>
        <Titled>New in Pinax since the last sync</Titled>
        <ul className={styles.List}>
          {news.map(({ line, way }) => (
            <li key={line}>
              <Words text={line} />
              {way !== null && (
                <Text as="div" size="medium" className={styles.Muted}>
                  <Way text={way} />
                </Text>
              )}
            </li>
          ))}
        </ul>
      </>
    )}
    {to_check !== null && (
      <>
        <Titled>One more thing for your agent</Titled>
        <Line>{to_check} Ask Claude Code to read them:</Line>
        <pre className={styles.Told}>
          /pinax --sync I ran the sync already: read what I wrote for you against the new manual
        </pre>
      </>
    )}
    {besides.length > 0 && (
      <>
        <Titled>What is left to do</Titled>
        {besides.map((said) => (
          <div key={said} className={styles.Told}>
            <Words text={said} />
          </div>
        ))}
      </>
    )}
    {news.length === 0 && to_check === null && besides.length === 0 && !asks && (
      <Line>There is nothing else to do.</Line>
    )}
  </>
)

export function SyncDialog({ version, close }: { version: string; close: () => void }) {
  const [stage, setStage] = useState(ASKING)
  const [isBusy, setBusy] = useState(false)
  const [wrong, setWrong] = useState<string | null>(null)
  useEffect(() => void planned().then(setStage), [])
  const plan = () => {
    setStage(ASKING)
    void planned().then(setStage)
  }
  const sync = () => {
    setBusy(true)
    void synced().then((next) => {
      setStage(next)
      setBusy(false)
    })
  }
  const answer = (on: boolean) => {
    setBusy(true)
    void answers(on)
      .catch(() => NO_ANSWER)
      .then((said) => {
        setBusy(false)
        setWrong(said)
        if (said === null) close()
      })
  }
  if (stage.is === 'synced' && stage.done.asks)
    return (
      <Dialog
        key="asks"
        title="Your brain is synced"
        width="large"
        onClose={() => {
          if (!isBusy) close()
        }}
        footerButtons={[
          { content: 'No', disabled: isBusy, onClick: () => answer(false) },
          { content: 'Yes, write them down', buttonType: 'primary', disabled: isBusy, onClick: () => answer(true) },
        ]}
      >
        <div className={styles.Says}>
          <Question wrong={wrong} />
          <DoneTold done={stage.done} />
        </div>
      </Dialog>
    )
  if (stage.is === 'synced')
    return (
      <Dialog
        key={stage.is}
        title={`Your brain is synced with Pinax ${version}`}
        width="large"
        onClose={close}
        footerButtons={[{ content: 'Done', buttonType: 'primary', autoFocus: true, onClick: close }]}
      >
        <div className={styles.Says}>
          <DoneTold done={stage.done} />
        </div>
      </Dialog>
    )
  const isTold = stage.is !== 'plan'
  return (
    <Dialog
      key={stage.is}
      title={`Sync your brain with Pinax ${version}`}
      width="large"
      onClose={() => {
        if (!isBusy) close()
      }}
      footerButtons={[
        { content: 'Not now', disabled: isBusy, onClick: close },
        {
          content: isTold ? 'Try again' : 'Sync',
          buttonType: 'primary',
          loading: isBusy,
          disabled: !isTold && stage.plan === null,
          autoFocus: isTold,
          onClick: isTold && stage.of === 'plan' ? plan : sync,
        },
      ]}
    >
      <div className={styles.Says} aria-live="polite">
        {stage.is === 'plan' && <PlanTold plan={stage.plan} />}
        {'why' in stage && <Banner variant="warning" title={STOPPED[stage.is]} description={<Why {...stage.why} />} />}
        {stage.is === 'silent' && <Banner variant="critical" title={UNKNOWN[stage.of]} description={NO_ANSWER} />}
      </div>
    </Dialog>
  )
}
