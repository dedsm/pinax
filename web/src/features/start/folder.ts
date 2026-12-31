export function folderOf(place: string) {
  const trimmed = place.trim().replace(/\/+$/, '')
  const cut = trimmed.lastIndexOf('/')
  if (cut < 0 || !/^(~?)\//.test(trimmed)) return null
  const within = trimmed.slice(0, cut)
  return { name: trimmed.slice(cut + 1), within: within === '~' ? 'your home folder' : within || '/' }
}
