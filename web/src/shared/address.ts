const LISTS = '/lists/'

export const DAY = '/'

export const COMPUTER = '/computer'

export const REPORTS = '/reports'

export const addressOf = (path: string) => `/${path.split('/').map(encodeURIComponent).join('/')}`

export const listAddress = (list: string) => `${LISTS}${list}`

export const WHAT_CHANGED = listAddress('changed')

export const INBOX = listAddress('inbox')

export const under = (folder: string, address: string) =>
  address.startsWith(folder) && !address.endsWith('.md') ? address.slice(folder.length) : null

export const listAt = (address: string) => under(LISTS, address)

export function pathAt(address: string) {
  const encoded = address.slice(1)
  try {
    return decodeURIComponent(encoded)
  } catch {
    return encoded
  }
}
