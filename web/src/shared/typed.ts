const TYPED_IN = 'input, textarea, select, [contenteditable]'

export const isTyped = ({ target }: KeyboardEvent) => target instanceof Element && target.closest(TYPED_IN) !== null
