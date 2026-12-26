import { type ReactNode, createContext, useContext } from 'react'
import type { PageNamed } from '../../generated'
import { Breadcrumbs, Heading, PageLayout } from '../../ui'
import { addressOf } from '../address'
import { follow } from '../opening/to'
import styles from './sheet.module.css'

export const LONG = 60
export const ITEMS = 12

export const BesideASession = createContext(false)

export const Titled = ({ id, name, children }: { id: string; name: ReactNode; children?: ReactNode }) => (
  <div className={`${styles.Head} ${children ? styles.Counted : ''}`}>
    <Heading as="h2" variant="medium" id={id} className={styles.Jump}>
      {name}
    </Heading>
    {children}
  </div>
)

export const Beside = ({ id, name, children }: { id?: string; name: string; children: ReactNode }) => (
  <section>
    <Heading as="h2" variant="small" id={id} className={styles.Beside}>
      {name}
    </Heading>
    {children}
  </section>
)

export const Above = ({ pages }: { pages: PageNamed[] }) =>
  pages.length > 0 && (
    <Breadcrumbs>
      {pages.map(({ path, title }) => (
        <Breadcrumbs.Item key={path} href={addressOf(path)} onClick={follow} className={styles.Crumb}>
          {title}
        </Breadcrumbs.Item>
      ))}
    </Breadcrumbs>
  )

interface LaidProps {
  pane: ReactNode
  beside: string
  isWide?: boolean
  children: ReactNode
}

export function Laid({ pane, beside, isWide = false, children }: LaidProps) {
  const isNarrowed = useContext(BesideASession)
  return (
    <div className={styles.Laid}>
      <PageLayout containerWidth="full" padding="none" columnGap="normal" rowGap="normal">
        <PageLayout.Content as="div" padding="none">
          <div className={`${styles.Sheet} ${pane || isWide ? '' : styles.Alone}`}>{children}</div>
          {isNarrowed && pane && <div className={styles.Laid}>{pane}</div>}
        </PageLayout.Content>
        {!isNarrowed && pane && (
          <PageLayout.Pane aria-label={beside} divider="none" padding="none">
            {pane}
          </PageLayout.Pane>
        )}
      </PageLayout>
    </div>
  )
}
