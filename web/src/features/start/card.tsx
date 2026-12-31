import { type FormEvent, type ReactNode, useEffect, useRef } from 'react'
import { toTheTitle } from '../../shared/opening/place'
import { Banner, Button, Heading, Link, Stack, Text } from '../../ui'
import styles from './start.module.css'

const SITE = 'https://dedsm.github.io/pinax/guides/'

export const GUIDES = {
  programs: 'install-the-programs-pinax-needs/',
  second: 'use-a-second-machine/',
  key: 'keep-the-stores-key/',
}

export const Outside = ({ to, children }: { to: string; children: ReactNode }) => (
  <Link href={to} inline target="_blank" rel="noreferrer">
    {children}
  </Link>
)

export const Guide = ({ to, children }: { to: keyof typeof GUIDES; children: ReactNode }) => (
  <Outside to={`${SITE}${GUIDES[to]}`}>{children}</Outside>
)

export const Says = ({ children }: { children: ReactNode }) => (
  <Text as="p" size="large" className={styles.Says}>
    {children}
  </Text>
)

export const Muted = ({ size = 'medium', children }: { size?: 'medium' | 'large'; children: ReactNode }) => (
  <Text as="p" size={size} className={styles.Muted}>
    {children}
  </Text>
)

export const Wrong = ({ title, says }: { title: string; says: string }) => (
  <Banner variant="critical" title={title} description={says} />
)

export interface Goes {
  name: string
  go: () => void
}

const TONES = { plain: '', good: styles.Good, own: styles.Own }

interface CardProps {
  icon: ReactNode
  tone?: 'plain' | 'good' | 'own'
  title: string
  back?: () => void
  aside?: ReactNode
  beside?: Goes
  then?: Goes
  isBusy?: boolean
  rows?: ReactNode
  children: ReactNode
}

export function Card({
  icon,
  tone = 'plain',
  title,
  back,
  aside,
  beside,
  then,
  isBusy = false,
  rows,
  children,
}: CardProps) {
  const isFirst = useRef(true)
  useEffect(() => {
    if (isFirst.current) toTheTitle()
    isFirst.current = false
  }, [])
  const submitted = (event: FormEvent) => {
    event.preventDefault()
    if (!isBusy) then?.go()
  }
  return (
    <main className={styles.Ground}>
      <Stack as="form" gap="none" className={styles.Card} onSubmit={submitted} noValidate>
        <div className={styles.Body}>
          <div className={`${styles.Tile} ${TONES[tone]}`}>{icon}</div>
          <Heading as="h1" variant="medium" className={styles.Title}>
            {title}
          </Heading>
          <div className={styles.Parts}>{children}</div>
        </div>
        {rows}
        {then && (
          <div className={styles.Foot}>
            {back && (
              <Button onClick={back} disabled={isBusy}>
                Back
              </Button>
            )}
            <Text size="medium" className={styles.Next}>
              {aside}
            </Text>
            {beside && (
              <Button onClick={beside.go} disabled={isBusy}>
                {beside.name}
              </Button>
            )}
            <Button type="submit" variant="primary" loading={isBusy}>
              {then.name}
            </Button>
          </div>
        )}
      </Stack>
    </main>
  )
}
