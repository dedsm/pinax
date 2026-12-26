import { type ReactNode, useEffect, useId, useState } from 'react'
import { pathAt } from '../../shared/address'
import { hide, isAMeeting, showAll, showOnly } from '../../shared/opening/opening'
import { isLetter } from '../../shared/typed'
import { ActionList, ActionMenu, EyeClosedIcon, EyeIcon, FileIcon, IconButton, Text } from '../../ui'
import styles from './privacy.module.css'

const PRIVATE = 'People, meetings, reviews, tasks, the Inbox and sessions'

const KEYS = 'Ctrl Shift H'

function isToTurn(event: KeyboardEvent) {
  const { ctrlKey, shiftKey, altKey, metaKey, isComposing } = event
  return isLetter(event, 'h') && ctrlKey && shiftKey && !altKey && !metaKey && !isComposing
}

function onKeysToTurn(turn: () => void) {
  const pressed = (event: KeyboardEvent) => {
    if (!isToTurn(event)) return
    event.preventDefault()
    event.stopPropagation()
    if (!event.repeat) turn()
  }
  document.addEventListener('keydown', pressed, true)
  return () => document.removeEventListener('keydown', pressed, true)
}

const Words = ({ says, children }: { says?: string; children: string }) => (
  <>
    <Text weight={says === undefined ? undefined : 'semibold'}>{children}</Text>{' '}
    {says !== undefined && (
      <Text as="div" size="small" className={styles.Says}>
        {says}
      </Text>
    )}
  </>
)

interface TurnsProps {
  icon: ReactNode
  choose: () => void
  says?: string
  children: string
}

const Turns = ({ icon, choose, says, children }: TurnsProps) => (
  <ActionList.Item onSelect={choose}>
    <ActionList.LeadingVisual>{icon}</ActionList.LeadingVisual>
    <Words says={says}>{children}</Words>
    <ActionList.TrailingVisual>
      {' '}
      <kbd className={styles.Keys}>{KEYS}</kbd>
    </ActionList.TrailingVisual>
  </ActionList.Item>
)

interface PrivacyProps {
  isHidden: boolean
  isAlone: boolean
  address: string
  title: string | null
}

export function PrivacyMenu({ isHidden, isAlone, address, title }: PrivacyProps) {
  const [isOpen, setOpen] = useState(false)
  const [meeting, setMeeting] = useState<string | null>(null)
  const named = useId()
  useEffect(
    () =>
      onKeysToTurn(() => {
        setOpen(false)
        if (isHidden) void showAll()
        else hide()
      }),
    [isHidden],
  )
  const path = pathAt(address)
  const open = (next: boolean) => {
    setOpen(next)
    if (next) void isAMeeting(path).then((is) => setMeeting(is ? address : null))
  }
  const isOfAMeeting = meeting === address && !isAlone
  return (
    <>
      <span id={named} hidden>
        {isHidden ? 'Privacy, on' : 'Privacy'}
      </span>
      <ActionMenu open={isOpen} onOpenChange={open}>
        <ActionMenu.Anchor>
          <IconButton
            aria-labelledby={named}
            aria-keyshortcuts="Control+Shift+H"
            icon={isHidden ? EyeClosedIcon : EyeIcon}
            variant="invisible"
          />
        </ActionMenu.Anchor>
        <ActionMenu.Overlay align="end" width="medium">
          <ActionList>
            {isHidden ? (
              <Turns icon={<EyeIcon />} choose={() => void showAll()}>
                Show everything
              </Turns>
            ) : (
              <Turns icon={<EyeClosedIcon />} choose={() => hide()} says={PRIVATE}>
                Hide what is private
              </Turns>
            )}
            {isOfAMeeting && (
              <ActionList.Item onSelect={() => (isHidden ? showOnly(path) : hide(path))}>
                <ActionList.LeadingVisual>
                  <FileIcon />
                </ActionList.LeadingVisual>
                {isHidden ? (
                  <Words>Show this page</Words>
                ) : (
                  <Words says={title ?? undefined}>Show only this page</Words>
                )}
              </ActionList.Item>
            )}
          </ActionList>
        </ActionMenu.Overlay>
      </ActionMenu>
    </>
  )
}
