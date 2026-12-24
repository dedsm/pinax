const TOKEN = 'pinax.token'

export const keptToken = () => sessionStorage.getItem(TOKEN)

export const keepToken = (token: string) => sessionStorage.setItem(TOKEN, token)

const SIDE = 'pinax.side'

const YEAR = 60 * 60 * 24 * 365

const KEPT = 150

export interface KeptSide {
  shown: boolean
  unfolded: Record<string, boolean>
}

const held = () =>
  document.cookie
    .split('; ')
    .find((one) => one.startsWith(`${SIDE}=`))
    ?.slice(SIDE.length + 1)

export function keptSide(): KeptSide {
  const [shown, ...branches] = (held() ?? '1').split('.')
  const unfolded = Object.fromEntries(branches.map((branch) => [branch.slice(1), branch.startsWith('1')]))
  return { shown: shown !== '0', unfolded }
}

// D-048
export function keepSide({ shown, unfolded }: KeptSide) {
  const branches = Object.entries(unfolded)
    .slice(-KEPT)
    .map(([id, open]) => `${open ? '1' : '0'}${id}`)
  const said = [shown ? '1' : '0', ...branches].join('.')
  document.cookie = `${SIDE}=${said}; Max-Age=${YEAR}; Path=/; SameSite=Strict`
}
