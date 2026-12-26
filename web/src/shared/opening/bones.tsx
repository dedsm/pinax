import { SkeletonBox } from '../../ui'
import styles from './bones.module.css'

const ROWS = ['55%', '40%', '55%', '40%', '55%', '40%', '55%']

const LINES = ['60%', '90%', '75%', '90%', '50%']

const SECONDS = ['60%', '70%']

export const Title = ({ width }: { width: string }) => <SkeletonBox className={styles.Title} width={width} />

export const Rows = () => (
  <div className={styles.Sheet}>
    {ROWS.map((width, at) => (
      <div key={at} className={styles.Row}>
        <SkeletonBox className={styles.Tile} />
        <div className={styles.Said}>
          <SkeletonBox width={width} />
          <SkeletonBox width={SECONDS[at % SECONDS.length]} height="0.75rem" />
        </div>
      </div>
    ))}
  </div>
)

export const Lines = () => (
  <div className={styles.Lines}>
    {LINES.map((width, at) => (
      <SkeletonBox key={at} width={width} />
    ))}
  </div>
)
