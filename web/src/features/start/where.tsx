import { FileDirectoryIcon } from '../../ui'
import { Card, Says, Wrong } from './card'
import { PlaceField, type PlaceProps, usePlace } from './place'
import type { Doing } from './steps'

interface WhereProps extends Doing, PlaceProps {
  back: () => void
  then: () => void
}

export function Where({ back, then, isBusy, failed, ...asked }: WhereProps) {
  const at = usePlace(asked)
  const go = () =>
    asked.during(async () => {
      if ((await at.takes(at.place)) !== null) then()
    })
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
      <PlaceField label="Folder" at={at} />
    </Card>
  )
}
