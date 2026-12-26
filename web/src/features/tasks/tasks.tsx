import { useId, useState } from 'react'
import type { TaskGroup, TaskRow, TasksOfPage, TasksWords } from '../../generated'
import { listAddress, pathAt } from '../../shared/address'
import { KindIcon } from '../../shared/kind'
import listStyles from '../../shared/list/list.module.css'
import { FIRST, Narrow, Row, narrowedIn } from '../../shared/list/row'
import { placeOf } from '../../shared/saving/saving'
import { Titled } from '../../shared/sheet/sheet'
import sheetStyles from '../../shared/sheet/sheet.module.css'
import { More, useCut } from '../../shared/text/cut'
import { Said } from '../../shared/text/said'
import { Blankslate, Button, CounterLabel, Heading, PageLayout, PlusIcon, SegmentedControl, Text } from '../../ui'
import { askForATask } from './changes'
import { Settle } from './settle'
import styles from './tasks.module.css'

const NEW = placeOf(pathAt(listAddress('tasks')), 'new')

function Task({ path, title, line, at, settles }: TaskRow) {
  const titled = useId()
  return (
    <li className={styles.Row} data-row={path}>
      <Row path={path} title={title} line={line} at={at} kind="task" blocked={null} titled={titled} />
      {settles && (
        <div className={styles.Tick}>
          <Settle settles={settles} text={title} titled={titled} tick />
        </div>
      )}
    </li>
  )
}

function Group({ name, rows, first }: TaskGroup & { first: number }) {
  const named = useId()
  const { shown, ...more } = useCut(rows, first, () => false)
  return (
    <section className={listStyles.Group}>
      <div className={listStyles.Head}>
        <Heading as="h2" variant="small" id={named} data-heads={name}>
          {name}
        </Heading>
        <CounterLabel>{rows.length}</CounterLabel>
      </div>
      <ul aria-labelledby={named} data-rows={name} className={listStyles.Sheet}>
        {shown.map((row) => (
          <Task {...row} key={row.path} />
        ))}
      </ul>
      <More {...more} />
    </section>
  )
}

export const TasksUnder = ({ name, rows, id }: TasksOfPage & { id: string }) => (
  <section className={sheetStyles.Section}>
    <Titled id={id} name={name}>
      <CounterLabel>{rows.length}</CounterLabel>
    </Titled>
    <ul aria-labelledby={id} data-rows={name} className={sheetStyles.Rows}>
      {rows.map((row) => (
        <Task {...row} key={row.path} />
      ))}
    </ul>
  </section>
)

export function TasksScreen({ title, narrow, none, open, finished, unread }: TasksWords) {
  const [words, setWords] = useState('')
  const [isOfFinished, setIsOfFinished] = useState(false)
  const { groups, nothing } = isOfFinished ? finished : open
  const found = narrowedIn(groups, words)
  return (
    <PageLayout containerWidth="large">
      <PageLayout.Header>
        <div className={styles.Named}>
          <Heading as="h1">{title}</Heading>
          {unread === null && (
            <Button data-changes={NEW} leadingVisual={PlusIcon} onClick={() => askForATask(NEW)}>
              New task
            </Button>
          )}
        </div>
      </PageLayout.Header>
      <PageLayout.Content>
        {unread === null ? (
          <>
            <div className={styles.Which}>
              <Narrow label={narrow} words={words} type={setWords} />
              <SegmentedControl aria-label="Which tasks" onChange={(at) => setIsOfFinished(at === 1)}>
                <SegmentedControl.Button selected={!isOfFinished} count={open.count}>
                  {open.name}
                </SegmentedControl.Button>
                <SegmentedControl.Button selected={isOfFinished} count={finished.count}>
                  {finished.name}
                </SegmentedControl.Button>
              </SegmentedControl>
            </div>
            {found.map((group) => (
              <Group {...group} first={isOfFinished ? FIRST : Infinity} key={`${isOfFinished} ${group.name}`} />
            ))}
            {nothing !== null && (
              <Blankslate>
                <Blankslate.Visual>
                  <KindIcon kind="task" size={24} />
                </Blankslate.Visual>
                <Blankslate.Heading as="h2">{nothing}</Blankslate.Heading>
              </Blankslate>
            )}
            {nothing === null && found.length === 0 && (
              <Text as="p" className={styles.None}>
                {none}
              </Text>
            )}
          </>
        ) : (
          <Said text={unread} />
        )}
      </PageLayout.Content>
    </PageLayout>
  )
}
