const LISTS = '/lists/'

export const listAddress = (list: string) => `${LISTS}${list}`

export const WHAT_CHANGED = listAddress('changed')

export const INBOX = listAddress('inbox')

export const listAt = (address: string) =>
  address.startsWith(LISTS) && !address.endsWith('.md') ? address.slice(LISTS.length) : null

export const TASKS = listAddress('tasks')

const TASK = '/tasks/'

export const taskAt = (address: string) =>
  address.startsWith(TASK) && !address.endsWith('.md') ? address.slice(TASK.length) : null

export function pathAt(address: string) {
  const encoded = address.slice(1)
  try {
    return decodeURIComponent(encoded)
  } catch {
    return encoded
  }
}
