import { inAQuery } from '../../network'
import type { Kinds, Place } from '../../shared/opening/offers'
import { SheetWaits } from '../../shared/sheet/waits'
import { PageScreen } from './page'

export const kinds = {
  page: {
    draw: (words, { address, marked }) => (
      <PageScreen {...(marked && 'page' in marked ? marked.page : words)} address={address} />
    ),
    tab: ({ tab }) => tab,
    entry: ({ list }) => list,
    isNarrow: ({ laid }) => 'plain' in laid,
    isPlain: ({ laid }) => 'plain' in laid,
    isPage: ({ is_page }) => is_page,
    isCompared: true,
    takesNotesAs: ({ takes_notes, picked }) => (takes_notes ? picked : null),
    worksOn: ({ laid, title }) => ('sheet' in laid && laid.sheet.review?.finished ? null : title),
    version: ({ version }) => version,
  },
} satisfies Partial<Kinds>

export const place: Place = {
  asks: (address) => `/api/page?path=${inAQuery(address.slice(1))}`,
  waits: SheetWaits,
  isTold: true,
}
