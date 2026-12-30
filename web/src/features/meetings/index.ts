import type { Follower } from '../../shared/opening/offers'
import { ClosingDialog } from './closing'
import { DecisionDialog } from './decision'
import { forgetNotes, putAside, takeBack } from './drafts'

export { ticksOf } from './changes'
export { CloseButton } from './closing'
export { DecisionButton } from './decision'
export { areMet, notesSeen, onNotes } from './drafts'
export { Earlier } from './earlier'
export { NotesBox, NotesNotSaved } from './notes'
export { SINCE, Undated } from './prepared'
export { ALSO, BETWEEN, Talked, ToCome, namesOf } from './talks'
export { MeetingBand, TopicBox, Unplanned } from './topic'

export const boxes = { decision: DecisionDialog, closing: ClosingDialog }

export const follower: Follower = { emptied: forgetNotes, hides: putAside, shows: takeBack }
