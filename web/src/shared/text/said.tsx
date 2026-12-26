import type { Stopping } from '../saving/saving'
import { Text } from '../../ui'
import styles from './said.module.css'

const CODE = /(`+)( ?)(.+?)\2\1(?!`)/s

const PARTS = 4

export function code(text: string) {
  const longest = Math.max(0, ...(text.match(/`+/g) ?? []).map((run) => run.length))
  const [fence, pad] = ['`'.repeat(longest + 1), longest ? ' ' : '']
  return `${fence}${pad}${text}${pad}${fence}`
}

export const Words = ({ text }: { text: string }) =>
  text.split(CODE).map((part, at) => {
    if (at % PARTS === 0) return part
    return at % PARTS === PARTS - 1 && <code key={at}>{part}</code>
  })

export const Why = ({ said, detail }: Stopping) => (
  <>
    <span>
      <Words text={said} />
    </span>
    {detail !== null && (
      <Text as="div" size="small" className={styles.Detail}>
        <Words text={detail} />
      </Text>
    )}
  </>
)

export const Said = ({ text }: { text: string }) => (
  <Text as="p" className={styles.Said}>
    <Words text={text} />
  </Text>
)
