import { useId, useState } from 'react'
import type { ComputerWords } from '../../generated'
import { NO_ANSWER } from '../../shared/answer'
import { COMPUTER } from '../../shared/address'
import { readAgainAt } from '../../shared/opening/opening'
import { Outside } from '../../shared/text/outside'
import { Words } from '../../shared/text/said'
import { Button, Heading, Label, Text, ToggleSwitch } from '../../ui'
import { looks, looksDaily } from './asks'
import styles from './computer.module.css'
import { Asks, Good, Muted, Part } from './part'

type Newest = ComputerWords['newest']

type Newer = NonNullable<Newest['newer']>

const SILENT = 'GitHub gave no answer. Try again later.'

function useLook() {
  const [isBusy, setBusy] = useState(false)
  const [wrong, setWrong] = useState<string | null>(null)
  const look = async () => {
    setBusy(true)
    setWrong(null)
    const said = await looks().then(
      ({ answered }) => (answered ? null : SILENT),
      () => NO_ANSWER,
    )
    await readAgainAt(COMPUTER)
    setWrong(said)
    setBusy(false)
  }
  return { isBusy, wrong, look: () => void look() }
}

const HowItIsHad = ({ newer: { ways, guide } }: { newer: Newer }) => (
  <>
    {ways.map(({ said, run }) => (
      <div key={said} className={styles.Way}>
        <Text as="p" size="medium" className={styles.Line}>
          <Words text={said} />
        </Text>
        {run !== null && <pre className={styles.Told}>{run}</pre>}
      </div>
    ))}
    <Muted>
      <Words text={guide.said} /> <Outside to={guide.to}>the guide</Outside>.
    </Muted>
  </>
)

const WhatIsNew = ({ newer: { new: lines, rest, notes } }: { newer: Newer }) => (
  <div className={styles.Way}>
    <Heading as="h3" variant="small">
      What is new
    </Heading>
    <ul className={styles.List}>
      {lines.map((line) => (
        <Text as="li" size="medium" key={line}>
          <Words text={line} />
        </Text>
      ))}
      <Text as="li" size="medium">
        {rest !== null && `${rest} `}
        <Outside to={notes}>All that changed</Outside>
      </Text>
    </ul>
  </div>
)

function Daily({ daily, kept }: { daily: boolean; kept: string | null }) {
  const [name, says] = [useId(), useId()]
  const [isBusy, setBusy] = useState(false)
  const [wrong, setWrong] = useState<string | null>(null)
  const turn = async () => {
    setBusy(true)
    const said = await looksDaily(!daily).then(
      ({ refused }) => refused,
      () => NO_ANSWER,
    )
    await readAgainAt(COMPUTER)
    setWrong(said)
    setBusy(false)
  }
  return (
    <div className={styles.Daily}>
      <div>
        <Text as="div" size="medium" id={name}>
          Look for a newer Pinax once a day, while Pinax is open
        </Text>
        <Text as="div" size="medium" className={styles.Muted} id={says}>
          It asks GitHub for the number of the latest one, and sends nothing about your brain.
          {kept !== null && (
            <>
              {' '}
              It cannot be changed here: the setting is <code>look_for_updates</code> in <code>{kept}</code>.
            </>
          )}
        </Text>
        {wrong !== null && (
          <Text as="div" size="small" className={styles.Wrong} role="alert">
            {wrong}
          </Text>
        )}
      </div>
      <ToggleSwitch
        aria-labelledby={name}
        aria-describedby={says}
        size="small"
        checked={daily}
        disabled={kept !== null || isBusy}
        onClick={() => void turn()}
      />
    </div>
  )
}

export function ThePinax({ version, newest }: { version: string; newest: Newest }) {
  const { newer, looked, daily, kept } = newest
  const { isBusy, wrong, look } = useLook()
  const again = (
    <Button
      size={newer === null ? 'medium' : 'small'}
      variant={newer === null ? 'default' : 'invisible'}
      loading={isBusy}
      onClick={look}
    >
      {looked === null ? 'Look for a newer one' : 'Look again'}
    </Button>
  )
  return (
    <Part
      name={newer === null ? `Pinax ${version}` : `Pinax ${newer.version} is out`}
      beside={
        <div className={styles.Beside}>
          {newer === null && looked !== null && <Good>The newest</Good>}
          {newer !== null && newer.by !== null && <Label>{newer.by}</Label>}
          {newer === null && again}
        </div>
      }
    >
      <div className={styles.Says}>
        {newer !== null && <Asks>{`You have ${version}.`}</Asks>}
        {newer !== null && <HowItIsHad newer={newer} />}
        {newer !== null && <WhatIsNew newer={newer} />}
        <div aria-live="polite">
          <div className={styles.Beside}>
            <Muted>{looked ?? 'Not looked yet.'}</Muted>
            {newer !== null && again}
          </div>
          {wrong !== null && <Asks>{wrong}</Asks>}
        </div>
        <Daily daily={daily} kept={kept} />
      </div>
    </Part>
  )
}
