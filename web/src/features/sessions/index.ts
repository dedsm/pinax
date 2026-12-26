import type { Follower } from '../../shared/opening/offers'
import { followSessions, forgetTitles, leavePage, readTitles } from './sessions'

export {
  NotStarted,
  PageSessions,
  SessionBeside,
  SessionsLost,
  SessionsMenu,
  SessionsOff,
  Switch,
  useReturnFromSession,
  useWhyOff,
} from './beside'
export { onSessions, sessionsSeen } from './sessions'

export const follower: Follower = {
  entered: followSessions,
  read: readTitles,
  emptied: forgetTitles,
  left: leavePage,
}
