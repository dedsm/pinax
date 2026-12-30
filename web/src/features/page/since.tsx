import { useContext, useSyncExternalStore } from 'react'
import type { Mark, PageScreen as PageShown, Piece, Plain, ReviewShown, Sheet, Talking } from '../../generated'
import { hideSince } from '../../shared/opening/opening'
import { showTheFirst } from '../../shared/opening/place'
import type { Visit } from '../../shared/opening/visit'
import { EDGE } from '../../shared/sheet/edge'
import { BesideASession } from '../../shared/sheet/sheet'
import { isMarkedItself } from '../../shared/text/cut'
import { isMarked, textOf } from '../../shared/text/pieces'
import { Button, IconButton, InfoIcon, PageLayout, Stack, Text, XIcon } from '../../ui'
import { ALSO, BETWEEN, SINCE, areMet, notesSeen, onNotes } from '../meetings'
import { OTHERS } from '../reviews'
import { useWhyOff } from '../sessions'
import { ABOVE, LINKED, LOG, hasPane } from './page'
import { headingOf } from './sections'
import { HISTORY, MENTIONED, PEOPLE, paneOf } from './sheet'
import styles from './since.module.css'

const DETAILS = 'its details'
const INTRODUCTION = 'its introduction'
const EVIDENCE = 'its evidence'

type Marks = { mark: Mark | null }

type Part = [name: string, isMarked: boolean]

const has = (of: Marks[] | undefined) => of?.some(isMarkedItself) ?? false

const goneOf = (piece: Piece) => (piece.is === 'marked' && piece.mark.how === 'gone' ? piece.mark.was[0] : undefined)

function ofText(body: Piece[]): Part[] {
  let name = INTRODUCTION
  return body.map((piece) => {
    const gone = goneOf(piece)
    const heading = headingOf(piece) ?? (gone && headingOf(gone))
    if (heading) name = textOf(heading.holds)
    return [name, isMarked(piece)]
  })
}

const ofTalking = ({ since, between, others, talks, groups }: Talking): Part[] => [
  [SINCE, has(since?.pages) || has(since?.done)],
  [BETWEEN, [...between, ...(others?.between ?? [])].some(({ promises }) => has(promises))],
  [talks?.name ?? '', talks !== null && (has(talks.rows) || has(talks.regular) || talks.often?.mark != null)],
  [ALSO, has(groups)],
]

function ofReview({ at, groups }: ReviewShown, text: Part[]): Part {
  const evidence = at === null ? undefined : text[at]?.[0]
  return [evidence ?? EVIDENCE, groups.some(({ rows }) => has(rows))]
}

function ofSheet(sheet: Sheet): Part[] {
  const { above, facts, next, to_come, summary, details, body, work, talking, review, saved } = sheet
  const text = ofText(body)
  const at = work?.at ?? talking?.at ?? body.length
  const isOfThePage =
    [above, next, to_come, summary, review?.due].some((one) => one?.mark != null) || has(facts) || has(details)
  return [
    [DETAILS, isOfThePage],
    [EVIDENCE, has(saved ?? undefined)],
    ...text.slice(0, at),
    ...(review ? [ofReview(review, text)] : []),
    ...(work ? [[work.name, has([...work.rows, ...work.finished])] satisfies Part] : []),
    ...(talking ? ofTalking(talking) : []),
    ...text.slice(at),
    [HISTORY, has(sheet.history)],
    [OTHERS, has(review?.others)],
    [PEOPLE, has(sheet.people)],
    [MENTIONED, has(sheet.mentions)],
  ]
}

const ofPlain = ({ fields, body, beside: { above, linked, log } }: Plain): Part[] => [
  [DETAILS, has(fields)],
  ...ofText(body),
  [ABOVE, has(above)],
  [LINKED, has(linked)],
  [LOG, has(log)],
]

function partsMarked({ retitled, laid }: PageShown): string[] {
  const parts = 'sheet' in laid ? ofSheet(laid.sheet) : ofPlain(laid.plain)
  const all: Part[] = [[DETAILS, retitled !== null], ...parts]
  return [...new Set(all.filter(([, isMarked]) => isMarked).map(([name]) => name))]
}

const inWords = (names: string[]) =>
  names.length > 1 ? `${names.slice(0, -1).join(', ')} and ${names.at(-1)}` : (names[0] ?? '')

const NOTES = 'Notes'

function useHasMetNotes(page: PageShown | null) {
  useSyncExternalStore(onNotes, notesSeen)
  const meeting = page && 'sheet' in page.laid ? page.laid.sheet.meeting : null
  return meeting !== null && areMet(meeting.path)
}

function useIsBesideAPane(page: PageShown | null) {
  const missing = useWhyOff()
  const isNarrowed = useContext(BesideASession)
  if (!page || isNarrowed) return false
  return 'sheet' in page.laid ? paneOf(page.laid.sheet, missing).isThere : hasPane(page.laid.plain.beside, missing)
}

export function Since({ visit }: { visit: Visit }) {
  const { now, marked, uncompared, hidden } = visit
  const page = typeof now === 'object' && now !== null && 'page' in now ? now.page : null
  const hasAPane = useIsBesideAPane(page)
  const hasMetNotes = useHasMetNotes(page)
  const all = page?.is_page && marked && 'page' in marked ? partsMarked(marked.page) : []
  const parts = all.filter((name) => name !== NOTES || !hasMetNotes)
  const said = uncompared ?? (parts.length > 0 ? `Changed since you last looked: ${inWords(parts)}` : null)
  const shown = said === hidden ? null : said
  const isThere = shown !== null
  return (
    <div className={isThere ? styles.Shown : undefined} data-since={isThere || undefined}>
      {isThere && <div className={styles.Side} />}
      <Stack className={isThere ? styles.Page : undefined} paddingInline={isThere ? EDGE : 'none'}>
        <PageLayout containerWidth="full" padding="none" columnGap="normal" rowGap="none">
          <PageLayout.Content as="div" padding="none">
            <div className={isThere ? `${styles.Ground} ${hasAPane ? '' : styles.Alone}` : undefined}>
              <div aria-live="polite" className={isThere ? styles.Line : undefined}>
                {isThere && (
                  <>
                    <span className={styles.Icon}>
                      <InfoIcon />
                    </span>
                    <Text weight="semibold" size="medium" className={styles.Said}>
                      {shown}
                    </Text>
                    {parts.length > 0 && (
                      <Button className={styles.Shows} onClick={showTheFirst}>
                        Show me
                      </Button>
                    )}
                    <IconButton
                      aria-label="Hide this line"
                      icon={XIcon}
                      variant="invisible"
                      className={styles.Cross}
                      onClick={() => hideSince(visit, shown)}
                    />
                  </>
                )}
              </div>
            </div>
          </PageLayout.Content>
          {isThere && hasAPane && (
            <PageLayout.Pane hidden={{ narrow: true, regular: false }} divider="none" padding="none">
              {null}
            </PageLayout.Pane>
          )}
        </PageLayout>
      </Stack>
    </div>
  )
}
