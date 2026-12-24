function asSheet() {
  const sheet = new CSSStyleSheet()
  const stands = made('template')
  document.adoptedStyleSheets.push(sheet)
  Object.defineProperty(stands, 'textContent', { set: (css: string) => sheet.replaceSync(css) })
  stands.remove = () => {
    document.adoptedStyleSheets = document.adoptedStyleSheets.filter((kept) => kept !== sheet)
    Element.prototype.remove.call(stands)
  }
  return stands
}

const made = document.createElement.bind(document)

// D-031
export function styleWithinThePolicy() {
  document.createElement = (tag: string, options?: ElementCreationOptions) =>
    tag === 'style' ? asSheet() : made(tag, options)
  HTMLSpanElement.prototype.setAttribute = function (name, value) {
    if (name === 'style') this.style.cssText = value
    else Element.prototype.setAttribute.call(this, name, value)
  }
}
