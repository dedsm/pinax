import { Checkbox, FormControl } from '../../ui'
import styles from './start.module.css'

interface BoxProps {
  name: string
  says: string
  isTicked: boolean
  tick: (isTicked: boolean) => void
  isBusy: boolean
}

export const Box = ({ name, says, isTicked, tick, isBusy }: BoxProps) => (
  <FormControl disabled={isBusy}>
    <Checkbox checked={isTicked} onChange={({ target }) => tick(target.checked)} />
    <FormControl.Label className={styles.Way}>{name}</FormControl.Label>
    <FormControl.Caption className={styles.Explains}>{says}</FormControl.Caption>
  </FormControl>
)
