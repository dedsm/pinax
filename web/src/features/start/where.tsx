import { useState } from 'react'
import { Button, FileDirectoryIcon, FormControl, TextInput } from '../../ui'
import { settles } from './asks'
import { Card, Says, Wrong } from './card'
import { folderOf } from './folder'
import styles from './start.module.css'
import type { Doing, During } from './steps'

const TAKEN = 'There is a folder here already, with files in it. Pinax leaves it as it is.'

const ANOTHER = 'Type another name, such as ~/my-brain'

function named(place: string, isThere: boolean) {
  const folder = folderOf(place)
  return folder && `${isThere ? 'The folder' : 'A new folder named'} ${folder.name}, in ${folder.within}.`
}

interface WhereProps extends Doing {
  place: string
  change: (place: string) => void
  chooses: (() => Promise<string | null>) | null
  during: During
  back: () => void
  then: () => void
}

export function Where({ place, change, chooses, during, back, then, isBusy, failed }: WhereProps) {
  const [wrong, setWrong] = useState<string | null>(null)
  const [chosen, setChosen] = useState<string | null>(null)
  const settle = async (typed: string) => {
    const said = await settles(typed)
    if ('settled' in said) {
      change(said.settled)
      setWrong(null)
      return said.settled
    }
    change('taken' in said ? said.taken : typed)
    setWrong('taken' in said ? TAKEN : said.refused)
    return null
  }
  const choose = async () => {
    const picked = await chooses?.()
    if (picked) await during(async () => setChosen(await settle(picked)))
  }
  const go = () =>
    during(async () => {
      if ((await settle(place)) !== null) then()
    })
  const caption =
    wrong === null
      ? named(place, chosen === place)
      : wrong === TAKEN
        ? `${ANOTHER}${chooses ? ', or choose an empty folder.' : '.'}`
        : null
  return (
    <Card
      icon={<FileDirectoryIcon size={24} />}
      title="Where should your brain be kept?"
      back={back}
      aside="Next: what opens your brain."
      then={{ name: 'Go on', go: () => void go() }}
      isBusy={isBusy}
    >
      <Says>Your brain is a folder on this computer. Unless you want it in another place, leave this as it is.</Says>
      {failed !== null && <Wrong title="Pinax could not look there" says={failed} />}
      <div className={`${styles.Folder} ${styles.Apart}`}>
        <FormControl>
          <FormControl.Label>Folder</FormControl.Label>
          <TextInput
            block
            leadingVisual={FileDirectoryIcon}
            spellCheck={false}
            value={place}
            onChange={({ target }) => {
              change(target.value)
              setWrong(null)
            }}
          />
          {wrong !== null && <FormControl.Validation variant="error">{wrong}</FormControl.Validation>}
          {caption !== null && <FormControl.Caption>{caption}</FormControl.Caption>}
        </FormControl>
        {chooses && (
          <Button className={styles.Beside} onClick={() => void choose()}>
            Choose a folder…
          </Button>
        )}
      </div>
    </Card>
  )
}
