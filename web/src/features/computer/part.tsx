import type { ReactNode, Ref } from 'react'
import { CheckCircleIcon, Heading, Text } from '../../ui'
import styles from './computer.module.css'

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
