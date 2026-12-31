import { AppIcon, DownloadIcon, PlusIcon } from '../../ui'
import { Card, Choice, Says, Wrong } from './card'

interface WelcomeProps {
  make: () => void
  open: () => void
  failed: string | null
}

export const Welcome = ({ make, open, failed }: WelcomeProps) => (
  <Card
    icon={<AppIcon />}
    tone="own"
    title="Welcome to Pinax"
    rows={
      <>
        <Choice
          icon={<PlusIcon size={24} />}
          name="Make a new brain"
          says="If this is your first time with Pinax."
          go={make}
        />
        <Choice
          icon={<DownloadIcon size={24} />}
          name="Open a brain you have"
          says="If you made one on another computer, and keep it online too."
          go={open}
        />
      </>
    }
  >
    <Says>
      Pinax keeps your second brain: your goals, your work, the people you meet and what you promised them. It is a
      folder of your own, and what leaves this computer is encrypted. There is none here yet.
    </Says>
    {failed !== null && <Wrong title="Pinax cannot begin" says={failed} />}
  </Card>
)
