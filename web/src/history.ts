export interface Stand {
  at: number
  top: number
}

export const host = () => location.host

export const addressHere = () => location.pathname

export function keyTaken() {
  const key = location.hash.slice(1)
  if (key) history.replaceState(history.state, '', location.pathname)
  return key
}

export const standHere = () => history.state as Stand | null

export const keepStand = (stand: Stand, address?: string) => history.replaceState(stand, '', address)

export const enter = (address: string, stand: Stand) => history.pushState(stand, '', address)

export const loadAt = (address: string) => location.replace(address)

export const toTheDay = () => location.assign('/')

export function onMoving(leaves: () => void, moved: (to: Stand | null) => void) {
  history.scrollRestoration = 'manual'
  addEventListener('hashchange', () => location.reload())
  addEventListener('pagehide', leaves)
  addEventListener('pageshow', ({ persisted }) => persisted && location.reload())
  addEventListener('popstate', ({ state }) => {
    if (!location.hash) moved(state as Stand | null)
  })
}
