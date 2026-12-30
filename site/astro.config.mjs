import starlight from '@astrojs/starlight'
import { defineConfig, passthroughImageService } from 'astro/config'
import linksValidator from 'starlight-links-validator'
import { commandsAlone } from './src/commands-alone.mjs'
import insteadOf from './src/styles/code.json' with { type: 'json' }

// Primer's colours follow attributes the app's page has; Starlight says its reader's choice in one of its own.
const primerFollowsTheReader = {
  name: 'primer-follows-the-reader',
  enforce: 'pre',
  transform(code, id) {
    if (!/@primer\/primitives\/.*\/themes\/(light|dark)\.css/.test(id)) return
    return ['light', 'dark'].reduce(
      (css, scheme) => css.replaceAll(`[data-color-mode="${scheme}"][data-${scheme}-theme="${scheme}"]`, `:root[data-theme='${scheme}']`),
      code,
    )
  },
}

// The themes of code write Primer's colours as they are: each becomes what Pinax has for it (scripts/check.d/colours).
const codeInPinaxColours = (theme) => {
  const coloured = (colour) => insteadOf[theme.type][colour?.toLowerCase()] ?? colour
  for (const [name, colour] of Object.entries(theme.colors)) theme.colors[name] = coloured(colour)
  for (const { settings } of theme.settings) settings.foreground = coloured(settings.foreground)
  return theme
}

const codeInPrimer = {
  borderColor: 'var(--borderColor-default)',
  codeBackground: 'var(--bgColor-muted)',
  frames: {
    frameBoxShadowCssValue: 'none',
    terminalBackground: 'var(--bgColor-muted)',
    terminalTitlebarBackground: 'var(--bgColor-neutral-muted)',
    terminalTitlebarBorderBottomColor: 'var(--borderColor-default)',
  },
}

const nameTheSearchAsItReads = `
  const search = document.querySelector('[data-open-modal]')
  const keys = [...search.querySelectorAll('kbd > kbd')]
  for (const key of keys) key.before(' ')
  search.setAttribute('aria-label', [search.getAttribute('aria-label'), ...keys.map((key) => key.textContent)].join(' '))
`

const part = (label, directory) => ({ label, items: [{ autogenerate: { directory } }] })

export default defineConfig({
  site: 'https://dedsm.github.io',
  base: '/pinax',
  trailingSlash: 'always',
  image: { service: passthroughImageService() },
  // Each copy the site is built in keeps its own: two builds share these packages.
  cacheDir: './.astro/cache',
  vite: { plugins: [primerFollowsTheReader] },
  integrations: [
    starlight({
      title: 'Pinax',
      description: 'A second brain in plain files on your own computer, which your coding agent keeps for you.',
      social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/dedsm/pinax' }],
      // The search's button shows its shortcut, which the name Starlight gives it leaves out: a person who speaks what they
      // read would not be understood (WCAG 2.5.3).
      head: [{ tag: 'script', attrs: { type: 'module' }, content: nameTheSearchAsItReads }],
      plugins: [linksValidator()],
      expressiveCode: { themes: ['github-dark-default', 'github-light-default'], customizeTheme: codeInPinaxColours, defaultProps: { wrap: true }, plugins: [commandsAlone()], styleOverrides: codeInPrimer },
      customCss: [
        '@primer/primitives/dist/css/functional/themes/light.css',
        '@primer/primitives/dist/css/functional/themes/dark.css',
        './src/styles/colours.css',
        '@primer/primitives/dist/css/functional/typography/typography.css',
        './src/styles/primer.css',
      ],
      sidebar: [
        part('Tutorials', 'tutorials'),
        part('How-to guides', 'guides'),
        part('Reference', 'reference'),
        part('Explanation', 'explanation'),
      ],
    }),
  ],
})
