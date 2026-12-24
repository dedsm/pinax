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
  Spinner,
  Stack,
  Text,
  TextInput,
  TreeView,
} from '@primer/react'
export {
  AlertIcon,
  CalendarIcon,
  CommentDiscussionIcon,
  FileIcon,
  GoalIcon,
  IterationsIcon,
  LogIcon,
  OrganizationIcon,
  PersonIcon,
  ProjectIcon,
  RocketIcon,
  SearchIcon,
  SidebarCollapseIcon,
  SidebarExpandIcon,
  StackIcon,
  SunIcon,
} from '@primer/octicons-react'

export const Ground = ({ children }: { children: ReactNode }) => (
  <ThemeProvider colorMode="auto">
    <BaseStyles>{children}</BaseStyles>
  </ThemeProvider>
)
