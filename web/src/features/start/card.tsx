import { type FormEvent, type ReactNode, useEffect, useId, useRef } from 'react'
import { toTheTitle } from '../../shared/opening/place'
import { Banner, Button, ChevronRightIcon, Heading, Link, Stack, Text } from '../../ui'
import styles from './start.module.css'

const SITE = 'https://dedsm.github.io/pinax/guides/'

export const GUIDES = {
  programs: 'install-the-programs-pinax-needs/',
  second: 'use-a-second-machine/',
  key: 'keep-the-stores-key/',
  signIn: 'sign-in-to-a-private-address/',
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

interface WrongProps {
  title: string
  says: ReactNode
  detail?: string | null
}

export const Wrong = ({ title, says, detail = null }: WrongProps) => (
  <Banner
    variant="critical"
    title={title}
    description={
      <>
        {says}
        {detail !== null && <pre className={styles.Detail}>{detail}</pre>}
      </>
    }
  />
)

interface ChoiceProps {
  icon: ReactNode
  name: string
  says: string
  go: () => void
  isBusy?: boolean
}

export function Choice({ icon, name, says, go, isBusy = false }: ChoiceProps) {
  const explains = useId()
  return (
    <div className={styles.Choice}>
      <div className={styles.Tile}>{icon}</div>
      <div>
        <Button variant="link" className={styles.Chosen} aria-describedby={explains} onClick={go} disabled={isBusy}>
          {name}
        </Button>
        <div id={explains}>
          <Muted>{says}</Muted>
        </div>
      </div>
      <ChevronRightIcon />
    </div>
  )
}

export interface Goes {
  name: string
  go: () => void
  isPlain?: boolean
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
  others?: ReactNode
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
  others,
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
            <Button type="submit" variant={then.isPlain ? 'default' : 'primary'} loading={isBusy}>
              {then.name}
            </Button>
          </div>
        )}
        {others}
      </Stack>
    </main>
  )
}
