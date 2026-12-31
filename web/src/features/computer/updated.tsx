import { useState } from 'react'
import type { ComputerWords } from '../../generated'
import { COMPUTER } from '../../shared/address'
import { NO_ANSWER } from '../../shared/answer'
import { readAgainAt } from '../../shared/opening/opening'
import { Words } from '../../shared/text/said'
import { Banner } from '../../ui'
import { retries } from './asks'
import { Asks } from '../../shared/part/part'

export function Updated({ title, text, again }: NonNullable<ComputerWords['updated']>) {
  const [isBusy, setBusy] = useState(false)
  const [wrong, setWrong] = useState<string | null>(null)
  const retry = async () => {
    setBusy(true)
    const said = await retries().then(
      () => null,
      () => NO_ANSWER,
    )
    await readAgainAt(COMPUTER)
    setWrong(said)
    setBusy(false)
  }
  return (
    <div aria-live="polite">
      <Banner
        variant={again ? 'warning' : 'success'}
        title={title}
        description={
          <>
            {text !== null && <Words text={text} />}
            {wrong !== null && <Asks>{wrong}</Asks>}
          </>
        }
        primaryAction={
          again && (
            <Banner.PrimaryAction loading={isBusy} onClick={() => void retry()}>
              Try again
            </Banner.PrimaryAction>
          )
        }
      />
    </div>
  )
}
