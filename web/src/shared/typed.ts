const TYPED_IN = 'input, textarea, select, [contenteditable]'

export const isLetter = ({ key, code }: KeyboardEvent, letter: string) =>
  /^[a-z]$/i.test(key) ? key.toLowerCase() === letter : code === `Key${letter.toUpperCase()}`

export const isTyped = ({ target }: KeyboardEvent) => target instanceof Element && target.closest(TYPED_IN) !== null
