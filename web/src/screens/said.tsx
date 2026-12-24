import { Text } from '../ui'
import styles from './said.module.css'

export const Said = ({ text }: { text: string }) => (
  <Text as="p" className={styles.Said}>
    {text.split('`').map((part, at) => (at % 2 ? <code key={at}>{part}</code> : part))}
  </Text>
)
