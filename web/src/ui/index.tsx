import '@primer/primitives/dist/css/primitives.css'
import '@primer/primitives/dist/css/functional/themes/light.css'
import '@primer/primitives/dist/css/functional/themes/dark.css'
import './colours.css'
import './ground.css'
import { BaseStyles, ThemeProvider } from '@primer/react'
import type { ReactNode } from 'react'
import icon from './app-icon.svg'

export {
  ActionList,
  ActionMenu,
  Banner,
  Breadcrumbs,
  Button,
  ButtonGroup,
  Checkbox,
  CounterLabel,
  Details,
  Dialog,
  FormControl,
  Heading,
  IconButton,
  Label,
  Link,
  NavList,
  PageLayout,
  ProgressBar,
  Radio,
  RadioGroup,
  SegmentedControl,
  SelectPanel,
  SkeletonBox,
  Spinner,
  Stack,
  Text,
  TextInput,
  Textarea,
  Timeline,
  ToggleSwitch,
  Tooltip,
  TreeView,
  UnderlineNav,
} from '@primer/react'
// D-050
export { Blankslate } from '@primer/react/experimental'
export {
  AlertIcon,
  ArchiveIcon,
  ArrowRightIcon,
  BellIcon,
  CalendarIcon,
  CheckCircleIcon,
  CheckIcon,
  ChecklistIcon,
  ChevronRightIcon,
  CircleIcon,
  CircleSlashIcon,
  CommentDiscussionIcon,
  CopyIcon,
  DeviceDesktopIcon,
  DotFillIcon,
  DownloadIcon,
  EyeClosedIcon,
  EyeIcon,
  FileDirectoryIcon,
  FileIcon,
  GearIcon,
  GitCommitIcon,
  GoalIcon,
  HistoryIcon,
  InboxIcon,
  InfoIcon,
  IssueDraftIcon,
  IterationsIcon,
  KebabHorizontalIcon,
  KeyIcon,
  LinkIcon,
  LockIcon,
  LogIcon,
  MilestoneIcon,
  OrganizationIcon,
  PersonIcon,
  PlusIcon,
  ProjectIcon,
  ReplyIcon,
  PulseIcon,
  RocketIcon,
  ScreenFullIcon,
  ScreenNormalIcon,
  SearchIcon,
  SidebarCollapseIcon,
  SidebarExpandIcon,
  StackIcon,
  BlockedIcon,
  PlugIcon,
  SunIcon,
  SyncIcon,
  TelescopeIcon,
  TerminalIcon,
  TrashIcon,
  TriangleDownIcon,
  UnlinkIcon,
  XIcon,
} from '@primer/octicons-react'

export const AppIcon = () => <img src={icon} alt="" width={56} height={56} />

export const Ground = ({ children }: { children: ReactNode }) => (
  <ThemeProvider colorMode="auto">
    <BaseStyles>{children}</BaseStyles>
  </ThemeProvider>
)
