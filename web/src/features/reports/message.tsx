import { useState } from 'react'
import type { ReportsTold } from '../../generated'
import { REPORTS } from '../../shared/address'
import { followTo } from '../../shared/opening/to'
import { Words } from '../../shared/text/said'
import { Banner } from '../../ui'
import { closes } from './asks'
import styles from './reports.module.css'

export function ReportsMessage({ told }: { told: ReportsTold | null }) {
  const [closed, setClosed] = useState<string | null>(null)
  if (told === null || closed === told.at) return null
  const close = () => {
    setClosed(told.at)
    void closes(told.at).catch(() => {})
  }
  return (
    <div className={styles.Message}>
      <Banner
        title={told.title}
        description={<Words text={told.newest} />}
        onDismiss={close}
        primaryAction={<Banner.PrimaryAction onClick={followTo(REPORTS)}>Read them</Banner.PrimaryAction>}
      />
    </div>
  )
}
