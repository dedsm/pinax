import '@primer/primitives/dist/css/primitives.css'
import '@primer/primitives/dist/css/functional/themes/light.css'
import '@primer/primitives/dist/css/functional/themes/dark.css'
import './ground.css'
import { BaseStyles, ThemeProvider } from '@primer/react'
import type { ReactNode } from 'react'

export {
  ActionList,
  Button,
  Checkbox,
  CounterLabel,
  Details,
  Dialog,
  Heading,
  IconButton,
  Label,
  Link,
  NavList,
  PageLayout,
  ProgressBar,
  Spinner,
  Stack,
  Text,
  TextInput,
  TreeView,
} from '@primer/react'
// D-050
export { Blankslate } from '@primer/react/experimental'
export {
  AlertIcon,
  CalendarIcon,
  ChecklistIcon,
  CommentDiscussionIcon,
  FileIcon,
  GoalIcon,
  InfoIcon,
  IterationsIcon,
  LogIcon,
  MilestoneIcon,
  OrganizationIcon,
  PersonIcon,
  ProjectIcon,
  RocketIcon,
  SearchIcon,
  SidebarCollapseIcon,
  SidebarExpandIcon,
  StackIcon,
  StopIcon,
  SunIcon,
} from '@primer/octicons-react'

export const Ground = ({ children }: { children: ReactNode }) => (
  <ThemeProvider colorMode="auto">
    <BaseStyles>{children}</BaseStyles>
  </ThemeProvider>
)
