export const onSize = (tell: () => void) => {
  addEventListener('resize', tell)
  return () => removeEventListener('resize', tell)
}

const NARROW = 768

const WIDE = 1280

export const isNarrow = () => innerWidth < NARROW

export const isWide = () => innerWidth >= WIDE

export const widthNow = () => innerWidth

export const onClosing = (isUnsaved: () => boolean) =>
  addEventListener('beforeunload', (event) => {
    if (isUnsaved()) event.preventDefault()
  })
