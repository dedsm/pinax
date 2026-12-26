import type { DayKind, PageKind } from '../generated'
import {
  ChecklistIcon,
  CommentDiscussionIcon,
  FileIcon,
  GoalIcon,
  IterationsIcon,
  LogIcon,
  MilestoneIcon,
  OrganizationIcon,
  PersonIcon,
  ProjectIcon,
  RocketIcon,
} from '../ui'

export const KINDS: Record<PageKind | DayKind, typeof FileIcon> = {
  goal: GoalIcon,
  initiative: RocketIcon,
  project: ProjectIcon,
  area: IterationsIcon,
  person: PersonIcon,
  meeting: CommentDiscussionIcon,
  organisation: OrganizationIcon,
  event: FileIcon,
  map: FileIcon,
  review: LogIcon,
  page: FileIcon,
  task: ChecklistIcon,
  milestone: MilestoneIcon,
}

export function KindIcon({ kind, ...shown }: { kind: PageKind | DayKind; size?: number; 'aria-label'?: string }) {
  const Icon = KINDS[kind]
  return <Icon {...shown} />
}
