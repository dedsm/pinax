const LISTS = '/lists/'

export const listAddress = (list: string) => `${LISTS}${list}`

export const WHAT_CHANGED = listAddress('changed')

export const INBOX = listAddress('inbox')

export const listAt = (address: string) =>
  address.startsWith(LISTS) && !address.endsWith('.md') ? address.slice(LISTS.length) : null

export function pathAt(address: string) {
  const encoded = address.slice(1)
  try {
    return decodeURIComponent(encoded)
  } catch {
    return encoded
  }
}
