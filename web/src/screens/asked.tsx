import { type ReactNode, useSyncExternalStore } from 'react'
import { changingSeen, onChanging } from '../changing'
import { Banner, Text } from '../ui'
import styles from './asked.module.css'
import { Words } from './said'

const BREAKS = /[\p{Cc}\p{Zl}\p{Zp}]/gu

export const onALine = (text: string) => text.replace(BREAKS, ' ')

export const Field = ({ id, label, children }: { id: string; label: string; children: ReactNode }) => (
  <div className={styles.Field}>
    <Text id={id} size="medium" weight="semibold">
      {label}
    </Text>
    {children}
  </div>
)

interface ToldProps {
  title?: string
  said: string | null
  saving?: boolean
  action?: ReactNode
}

export const Told = ({ title, said, saving = false, action }: ToldProps) => (
  <div aria-live="polite" className={saving || said !== null ? styles.Refused : undefined}>
    {saving && <Banner layout="compact" title="Saving…" />}
    {!saving && said !== null && (
      <Banner
        variant="critical"
        layout="compact"
        title={title}
        description={<Words text={said} />}
        primaryAction={action}
      />
    )}
  </div>
)

export function Refused({ title }: { title: string }) {
  const { saving, refused } = useSyncExternalStore(onChanging, changingSeen)
  return <Told title={title} said={refused} saving={saving} />
}
