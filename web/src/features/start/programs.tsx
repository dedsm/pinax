import { Fragment } from 'react'
import { AlertIcon, CopyIcon, IconButton, Text } from '../../ui'
import { Outside } from '../../shared/text/outside'
import { Card, Guide, Muted, Says, Wrong } from './card'
import styles from './start.module.css'
import type { Begins, Doing } from './steps'

interface ProgramsProps extends Doing {
  first: Begins
  isStillMissing: boolean
  again: () => void
}

const Line = ({ line }: { line: string }) => (
  <div className={styles.Line}>
    <code className={styles.Typed}>{line}</code>
    <IconButton icon={CopyIcon} aria-label="Copy the line" onClick={() => void navigator.clipboard.writeText(line)} />
  </div>
)

function Steps({ install, them, isMac }: { install: NonNullable<Begins['install']>; them: string; isMac: boolean }) {
  return (
    <>
      <Says>
        <strong>{`To install ${them}:`}</strong>
      </Says>
      <ol className={styles.List}>
        {install.needs_homebrew && (
          <li>
            Install Homebrew, which brings free programs to a Mac: get its installer, the file that ends in .pkg, from{' '}
            <Outside to="https://brew.sh/">its website</Outside>, and open it.
          </li>
        )}
        <li>
          {isMac
            ? 'Open the program Terminal, copy this line into it and press Enter:'
            : 'Open the program Terminal, copy this line into it and press Enter. It asks for the password of this computer, and shows nothing while you type it.'}
          <Line line={install.line} />
        </li>
        <li>When it has ended, come back here and press Look again.</li>
      </ol>
    </>
  )
}

export function Programs({ first, isStillMissing, again, isBusy, failed }: ProgramsProps) {
  const { programs, install, is_mac: isMac } = first
  const areBoth = programs.every((program) => !program.is_here)
  const them = areBoth ? 'them' : 'it'
  return (
    <Card
      icon={<AlertIcon size={24} />}
      title={areBoth ? 'Two programs are missing on this computer' : 'One program is missing on this computer'}
      aside="Nothing has been made yet."
      then={{ name: 'Look again', go: again }}
      isBusy={isBusy}
    >
      <Says>Pinax needs two free programs. {areBoth ? 'Neither of them is here.' : 'One of them is not here.'}</Says>
      <div aria-live="polite" className={styles.Told}>
        {failed !== null && <Wrong title="Pinax could not look" says={failed} />}
        {failed === null && isStillMissing && (
          <Wrong
            title={areBoth ? 'They are still missing.' : 'It is still missing.'}
            says="Look in Terminal whether the line has ended, and what it said last."
          />
        )}
      </div>
      <dl className={styles.Facts}>
        {programs.map(({ name, does, is_here: isHere }) => (
          <Fragment key={name}>
            <Text as="dt" size="large" className={styles.Of}>
              {name}
            </Text>
            <dd className={styles.Fact}>
              <Text as="div" size="large" weight={isHere ? 'normal' : 'semibold'}>
                {isHere ? 'Is here' : 'Is missing'}
              </Text>
              <Muted>{does}</Muted>
            </dd>
          </Fragment>
        ))}
      </dl>
      {install ? (
        <Steps install={install} them={them} isMac={isMac} />
      ) : (
        <Says>
          Pinax does not know how this system installs programs. Install {them} as you install others here, then press{' '}
          Look again.
        </Says>
      )}
      <div className={styles.After}>
        <Muted>
          Someone else looks after this computer, or you want help? The guide{' '}
          <Guide to="programs">Install the programs Pinax needs</Guide> says more.
        </Muted>
      </div>
    </Card>
  )
}
