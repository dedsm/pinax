export function keysOf<T>(shown: T[], named: (one: T) => string = (one) => JSON.stringify(one)): string[] {
  const times = new Map<string, number>()
  return shown.map((one) => {
    const name = named(one)
    const time = times.get(name) ?? 0
    times.set(name, time + 1)
    return `${time} ${name}`
  })
}
