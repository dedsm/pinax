import { useId } from 'react'
import type { EarlierMeeting } from '../../generated'
import { addressOf } from '../../shared/address'
import { KindIcon } from '../../shared/kind'
import { follow } from '../../shared/opening/to'
import { Beside } from '../../shared/sheet/sheet'
import styles from '../../shared/sheet/sheet.module.css'
import { More, isMarkedItself, useCut } from '../../shared/text/cut'
import { Marked } from '../../shared/text/mark'
import { Link, Text } from '../../ui'

const NEAR = 6
const EARLIER = 'Earlier meetings'

export function Earlier({ of }: { of: EarlierMeeting[] }) {
  const id = useId()
  const { shown, ...more } = useCut(of, NEAR, isMarkedItself)
  if (of.length === 0) return null
  return (
    <Beside id={id} name={EARLIER}>
      <ul aria-labelledby={id} className={styles.Near}>
        {shown.map(({ path, day, said, mark }) => (
          <li key={path}>
            <Marked mark={mark} page={path}>
              <div className={styles.Before}>
                <span className={styles.Icon}>
                  <KindIcon kind="meeting" />
                </span>
                <span className={styles.About}>
                  <Text size="medium">
                    <Link href={addressOf(path)} onClick={follow} className={styles.Whole}>
                      {day}
                    </Link>
                  </Text>
                  <Text size="small" className={styles.Muted}>
                    {said}
                  </Text>
                </span>
              </div>
            </Marked>
          </li>
        ))}
      </ul>
      <More {...more} />
    </Beside>
  )
}
