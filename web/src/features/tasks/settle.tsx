import { type KeyboardEvent, type MouseEvent, useId } from 'react'
import type { Settles } from '../../generated'
import { isPressed } from '../../shared/shortcuts'
import { Button, CheckIcon, IconButton } from '../../ui'
import { finishTask } from './changes'
import styles from './settle.module.css'

interface Props {
  settles: Settles
  text: string
  titled: string
  tick?: boolean
}

function pressed(event: KeyboardEvent) {
  if (event.repeat && isPressed('finish', event.nativeEvent)) event.preventDefault()
}

export function Settle({ settles: { task, name }, text, titled, tick }: Props) {
  const says = useId()
  const settling = {
    'data-settles': task,
    'aria-labelledby': `${says} ${titled}`,
    size: 'small' as const,
    onKeyDown: pressed,
    onClick: ({ currentTarget, detail }: MouseEvent) => {
      if (detail <= 1) finishTask(currentTarget.closest('[data-row]'), task, text)
    },
  }
  return (
    <div className={tick ? styles.Tick : styles.Settle}>
      <span id={says} hidden>
        {`${name}:`}
      </span>
      {tick ? <IconButton {...settling} icon={CheckIcon} variant="invisible" /> : <Button {...settling}>{name}</Button>}
    </div>
  )
}
