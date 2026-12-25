export const timeOfDay = () => new Date().toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })

export function after(ms: number, then: () => void) {
  const waits = setTimeout(then, ms)
  return () => clearTimeout(waits)
}
