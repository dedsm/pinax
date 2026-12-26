import { type ComponentType, useLayoutEffect, useSyncExternalStore } from 'react'
import { type Boxes, isAsked, onSaving, returnToPlace, savingSeen } from './saving'

export type Drawn = { [Of in keyof Boxes]: ComponentType<Boxes[Of] & { shuts: number; now: number }> }

export function AskedBox({ boxes, shuts }: { boxes: Drawn; shuts: number }) {
  const { asked } = useSyncExternalStore(onSaving, savingSeen)
  useLayoutEffect(returnToPlace, [asked])
  if (!isAsked(asked, shuts)) return null
  const Box = boxes[asked.of] as ComponentType<typeof asked.given & { shuts: number; now: number }>
  return <Box {...asked.given} shuts={asked.shuts} now={shuts} />
}
