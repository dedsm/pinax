import type { Kinds } from '../../shared/opening/offers'
import { CaptureDialog } from './capture'
import { InboxScreen } from './inbox'
import { ProjectDialog } from './project'

export const kinds = {
  inbox: { draw: (words) => <InboxScreen {...words} />, tab: ({ title }) => title, isNarrow: () => true },
} satisfies Partial<Kinds>

export const boxes = { capture: CaptureDialog, project: ProjectDialog }
