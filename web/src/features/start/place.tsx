import { useState } from 'react'
import type { Answers } from '../../generated'
import { Button, FileDirectoryIcon, FormControl, TextInput } from '../../ui'
import { settles } from './asks'
import { folderOf } from './folder'
import styles from './start.module.css'
import type { During } from './steps'

const TAKEN = 'There is a folder here already, with files in it. Pinax leaves it as it is.'

const ANOTHER = 'Type another name, such as ~/my-brain'

function named(place: string, isThere: boolean) {
  const folder = folderOf(place)
  return folder && `${isThere ? 'The folder' : 'A new folder named'} ${folder.name}, in ${folder.within}.`
}

export interface PlaceProps {
  place: string
  change: (place: string) => void
  chooses: (() => Promise<string | null>) | null
  during: During
}

export function usePlace({ place, change, chooses, during }: PlaceProps) {
  const [wrong, setWrong] = useState<string | null>(null)
  const [chosen, setChosen] = useState<string | null>(null)
  const takes = async (typed: string, asks: (place: string) => Promise<Answers['placed']> = settles) => {
    const said = await asks(typed)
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
    if (picked) await during(async () => setChosen(await takes(picked)))
  }
  const type = (typed: string) => {
    change(typed)
    setWrong(null)
  }
  return { place, wrong, isThere: chosen === place, choose: chooses && choose, takes, type }
}

function captionOf({ place, wrong, isThere, choose }: ReturnType<typeof usePlace>, usual: string | null) {
  if (wrong === null) return place === usual ? null : named(place, isThere)
  return wrong === TAKEN ? `${ANOTHER}${choose ? ', or choose an empty folder.' : '.'}` : null
}

interface PlaceFieldProps {
  label: string
  at: ReturnType<typeof usePlace>
  usual?: string | null
}

export function PlaceField({ label, at, usual = null }: PlaceFieldProps) {
  const { place, wrong, choose, type } = at
  const caption = captionOf(at, usual)
  return (
    <div className={`${styles.Folder} ${styles.Apart}`}>
      <FormControl>
        <FormControl.Label>{label}</FormControl.Label>
        <TextInput
          block
          leadingVisual={FileDirectoryIcon}
          spellCheck={false}
          value={place}
          onChange={({ target }) => type(target.value)}
        />
        {wrong !== null && <FormControl.Validation variant="error">{wrong}</FormControl.Validation>}
        {caption !== null && <FormControl.Caption>{caption}</FormControl.Caption>}
      </FormControl>
      {choose && (
        <Button className={styles.Beside} onClick={() => void choose()}>
          Choose a folder…
        </Button>
      )}
    </div>
  )
}
