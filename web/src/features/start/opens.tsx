import { FormControl, LockIcon, Radio, RadioGroup } from '../../ui'
import { Card, Says, Wrong } from './card'
import styles from './start.module.css'
import type { Begins, Doing, Way } from './steps'

interface OpensProps extends Doing {
  keys: Begins['keys']
  way: Way
  change: (way: Way) => void
  back: () => void
  then: () => void
}

const NEXT = {
  password: 'Next: you choose the password.',
  gpg: 'Next: your brain is ready.',
  file: 'Next: you save a copy of its key.',
}

export function Opens({ keys, way, change, back, then, isBusy, failed }: OpensProps) {
  const ways: { way: Way; name: string; says: string }[] = [
    {
      way: { is: 'password' },
      name: 'A password',
      says: 'The simple choice. On another computer you need the address of your brain and this password, and nothing else.',
    },
    ...keys.map(({ id, whose }) => ({
      way: { is: 'gpg', id, whose } as const,
      name: `The GPG key you have here: ${whose}`,
      says: 'If you use GPG already, and keep a copy of this key off this computer. Whoever loses it loses the brain.',
    })),
    {
      way: { is: 'file' },
      name: 'A key file',
      says: 'If you want the key nowhere online, not even locked. You keep the file yourself and need it on each new computer. Whoever loses it cannot open the brain there.',
    },
  ]
  const valueOf = (way: Way) => (way.is === 'gpg' ? way.id : way.is)
  return (
    <Card
      icon={<LockIcon size={24} />}
      title="What should open your brain?"
      back={back}
      aside={NEXT[way.is]}
      then={{ name: way.is === 'password' ? 'Go on' : 'Make my brain', go: then }}
      isBusy={isBusy}
    >
      <Says>
        What leaves this computer is encrypted. To open your brain on another computer, or here after you lock it, you
        need one of these. Day to day you are not asked.
      </Says>
      {failed !== null && <Wrong title="Your brain could not be made" says={failed} />}
      <RadioGroup name="opens">
        <RadioGroup.Label visuallyHidden>What opens it</RadioGroup.Label>
        <div className={styles.Ways}>
          {ways.map(({ way: one, name, says }) => (
            <FormControl key={valueOf(one)} disabled={isBusy}>
              <Radio
                className={styles.Radio}
                value={valueOf(one)}
                checked={valueOf(one) === valueOf(way)}
                onChange={() => change(one)}
              />
              <FormControl.Label className={styles.Way}>{name}</FormControl.Label>
              <FormControl.Caption className={styles.Explains}>{says}</FormControl.Caption>
            </FormControl>
          ))}
        </div>
      </RadioGroup>
    </Card>
  )
}
