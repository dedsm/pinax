import '@primer/primitives/dist/css/primitives.css'
import '@primer/primitives/dist/css/functional/themes/light.css'
import '@primer/primitives/dist/css/functional/themes/dark.css'
import './ground.css'
import { BaseStyles, ThemeProvider } from '@primer/react'
import type { ReactNode } from 'react'

export { Button, Checkbox, Details, Heading, Label, Link, PageLayout, Spinner, Stack, Text } from '@primer/react'

export const Ground = ({ children }: { children: ReactNode }) => (
  <ThemeProvider colorMode="auto">
    <BaseStyles>{children}</BaseStyles>
  </ThemeProvider>
)
