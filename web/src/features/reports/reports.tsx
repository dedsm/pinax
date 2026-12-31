import { useId, useRef, useState } from 'react'
import type { ReportKind, ReportWords, ReportsWords } from '../../generated'
import { REPORTS } from '../../shared/address'
import { Muted, Turns } from '../../shared/part/part'
import parts from '../../shared/part/part.module.css'
import { Words } from '../../shared/text/said'
import { Banner, Button, Heading, Label, PageLayout, Text } from '../../ui'
import { answers, putAway } from './asks'
import styles from './reports.module.css'

export const TITLE = 'Reports about Pinax'

const COLOURS = { fault: 'danger', wish: 'accent', around: 'attention' } as const satisfies Record<ReportKind, string>

function Report({ id, kind, named, when, page, text, beside, copy }: ReportWords) {
  const row = useRef<HTMLLIElement>(null)
  const says = useId()
  const [isCopied, setCopied] = useState(false)
  const copies = () => void navigator.clipboard.writeText(copy).then(() => setCopied(true))
  return (
    <li ref={row} data-row={id} className={`${parts.Part} ${styles.Report}`}>
      <div className={styles.Beside}>
        <Label variant={COLOURS[kind]}>{named}</Label>
        <Text size="medium" className={parts.Muted}>
          {page === null ? when : `${when} · ${page}`}
        </Text>
      </div>
      <div className={styles.Says}>
        <Text as="p" id={says} className={styles.Line}>
          <Words text={text} />
        </Text>
        {beside !== null && (
          <Muted>
            <Words text={beside} />
          </Muted>
        )}
      </div>
      <div className={styles.Beside}>
        <Button aria-describedby={says} onClick={copies}>
          Copy
        </Button>
        <Button aria-describedby={says} data-settles onClick={() => putAway(row.current, id)}>
          Done
        </Button>
        <Text size="medium" className={parts.Muted} aria-live="polite">
          {isCopied && 'Copied'}
        </Text>
      </div>
    </li>
  )
}

export const ReportsScreen = ({ wanted, unread, reports }: ReportsWords) => (
  <PageLayout containerWidth="medium">
    <PageLayout.Header>
      <Heading as="h1" data-heads={TITLE}>
        {TITLE}
      </Heading>
      <Text as="p" className={parts.Muted}>
        What your agents ran into while they used it. They stay in this brain.
      </Text>
    </PageLayout.Header>
    <PageLayout.Content>
      <div className={styles.Parts}>
        {unread !== null && (
          <Banner variant="warning" title="Not every report can be read" description={<Words text={unread} />} />
        )}
        {reports.length > 0 && (
          <ul aria-label={TITLE} data-rows={TITLE} className={styles.Reports}>
            {reports.map((report) => (
              <Report {...report} key={report.id} />
            ))}
          </ul>
        )}
        <div className={`${parts.Part} ${styles.Setting}`}>
          <Turns name="Ask agents to report what went wrong with Pinax" isOn={wanted} at={REPORTS} turn={answers}>
            They write down a fault, a wish, or a time they went around a feature. Nothing is sent anywhere.
          </Turns>
        </div>
      </div>
    </PageLayout.Content>
  </PageLayout>
)
