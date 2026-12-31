import { type ReactNode, type Ref, useId, useState } from 'react'
import { CheckCircleIcon, Heading, Text, ToggleSwitch } from '../../ui'
import { NO_ANSWER } from '../answer'
import { readAgainAt } from '../opening/opening'
import { Words } from '../text/said'
import styles from './part.module.css'

interface PartProps {
  name: string
  at?: string
  heading?: Ref<HTMLHeadingElement>
  beside?: ReactNode
  children?: ReactNode
}

export const Part = ({ name, at, heading, beside, children }: PartProps) => (
  <section className={styles.Part}>
    <div className={styles.Head}>
      <Heading as="h2" ref={heading} variant="small" className={styles.Name} tabIndex={-1} data-changes={at}>
        {name}
      </Heading>
      {beside}
    </div>
    {children}
  </section>
)

export const Muted = ({ children }: { children: ReactNode }) => (
  <Text as="p" size="medium" className={styles.Muted}>
    {children}
  </Text>
)

export const Asks = ({ children }: { children: string }) => (
  <Text as="p" size="medium" className={styles.Line}>
    {children}
  </Text>
)

export const Good = ({ children }: { children: string }) => (
  <Text size="medium" className={styles.Good}>
    <CheckCircleIcon />
    {children}
  </Text>
)

// D-042
const withoutTheIdEverySwitchShares = (at: HTMLDivElement | null) =>
  at?.querySelector('#loadingLabel')?.removeAttribute('id')

interface TurnsProps {
  name: string
  isOn: boolean
  isKept?: boolean
  at: string
  turn: (on: boolean) => Promise<string | null>
  children: ReactNode
}

export function Turns({ name, isOn, isKept = false, at, turn, children }: TurnsProps) {
  const [named, says] = [useId(), useId()]
  const [turning, setTurning] = useState<boolean | null>(null)
  const [wrong, setWrong] = useState<string | null>(null)
  const press = async () => {
    setTurning(isOn)
    const said = await turn(!isOn).catch(() => NO_ANSWER)
    await readAgainAt(at)
    setWrong(said)
    setTurning(null)
  }
  return (
    <div ref={withoutTheIdEverySwitchShares} className={styles.Turns}>
      <div>
        <Text as="div" size="medium" id={named}>
          {name}
        </Text>
        <Text as="div" size="medium" className={styles.Muted} id={says}>
          {children}
        </Text>
        {wrong !== null && (
          <Text as="div" size="small" className={styles.Wrong} role="alert">
            <Words text={wrong} />
          </Text>
        )}
      </div>
      <ToggleSwitch
        aria-labelledby={named}
        aria-describedby={says}
        size="small"
        checked={turning ?? isOn}
        disabled={isKept || turning !== null}
        onClick={() => void press()}
      />
    </div>
  )
}
