// The Pinax app: a window around `pinax web`, which it starts, shows and stops (D-089, D-092). It holds nothing of Pinax's logic.
const { app, BrowserWindow, dialog, ipcMain, Menu, screen, session, shell } = require('electron')
const { spawn } = require('node:child_process')
const { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } = require('node:fs')
const { basename, delimiter, join } = require('node:path')
const { createInterface } = require('node:readline')

const { name, pinax } = require('./package.json')

const ADDRESS = /^http:\/\/127\.0\.0\.1:\d+\/#/
const AGAIN = 'pinax-app:'
// What the app starts itself again with after an update, to open the page that asked for it (D-108).
const UPDATED = '--updated'
// What is private stays hidden over an update: `pinax web` is started with it, once.
const HIDDEN = '--hidden'
const ASKED_FOR_BY_A_SESSION = ['clipboard-read', 'clipboard-sanitized-write']
const OPENED_ELSEWHERE = ['http:', 'https:', 'mailto:']
const KEPT = 'window.json'
const MOST_SAID = 4000
const SHELL_SAYS_WITHIN = 10_000
// Where Homebrew puts programs: what it brings while Pinax waits for it is in no variable the app was started with.
const BROUGHT_TO_A_MAC = ['/opt/homebrew/bin', '/usr/local/bin']
const MARK = ['_PINAX_APP_', 'VARIABLES_']
// Electron is node for the one line it runs there; the others keep oh-my-zsh from asking to update and from opening tmux.
const FOR_THE_SHELL = {
  ELECTRON_RUN_AS_NODE: '1',
  DISABLE_AUTO_UPDATE: 'true',
  ZSH_TMUX_AUTOSTARTED: 'true',
  ZSH_TMUX_AUTOSTART: 'false',
}

const home = join(app.getPath('appData'), name)
app.setPath('userData', home)
app.commandLine.appendSwitch('host-resolver-rules', 'MAP * ~NOTFOUND, EXCLUDE 127.0.0.1')
app.commandLine.appendSwitch('no-proxy-server')

let window = null
let server = null
let asked = null
let isUpdated = process.argv.includes(UPDATED)
let isHidden = process.argv.includes(HIDDEN)
let leaving = null
let last = []

function keepsItsWindowAlone() {
  if (!existsSync(home)) return
  for (const file of readdirSync(home)) {
    if (file !== KEPT && !file.startsWith('Singleton')) rmSync(join(home, file), { recursive: true, force: true })
  }
}

function ends(pid, by = 'SIGKILL') {
  try {
    process.kill(pid, by)
  } catch {
    // It ended by itself.
  }
}

function variablesIn(heard) {
  try {
    const told = JSON.parse(heard.split(MARK.join(''))[1])
    for (const name of Object.keys(FOR_THE_SHELL)) {
      if (name in process.env) told[name] = process.env[name]
      else delete told[name]
    }
    return told
  } catch {
    return process.env
  }
}

// An app that a menu starts has not the PATH or the PINAX_DIR a terminal has, so the person's shell, started as a terminal
// starts it, is asked for them once. It is hung up on as soon as it has said them, with what its files left running, as a
// terminal does when it closes.
function asksTheShell(then) {
  // The mark is in two parts there, so that a shell that prints its commands before it runs them does not say it.
  const mark = MARK.map((part) => `"${part}"`).join(' + ')
  const says = `'${process.execPath.replaceAll("'", `'\\''`)}' -p '${mark} + JSON.stringify(process.env) + ${mark}'`
  const run = spawn(process.env.SHELL || '/bin/sh', ['-l', '-i', '-c', says], {
    detached: true,
    env: { ...process.env, ...FOR_THE_SHELL },
    stdio: ['ignore', 'pipe', 'ignore'],
  })
  let heard = ''
  const isDone = () => {
    if (asked !== run) return
    asked = null
    clearTimeout(late)
    ends(-run.pid, 'SIGHUP')
    run.stdout.destroy()
    then(variablesIn(heard))
  }
  asked = run
  const late = setTimeout(isDone, SHELL_SAYS_WITHIN)
  run.stdout.setEncoding('utf8').on('data', (words) => {
    heard += words
    if (heard.split(MARK.join('')).length > 2) isDone()
  })
  run.on('error', isDone)
  run.on('close', isDone)
}

function start() {
  if (!existsSync(pinax)) {
    says('Pinax was not found', `The app looked for it at ${pinax}. Install Pinax again, then start it here.`)
    return
  }
  says('Pinax is starting')
  asksTheShell(serves)
}

function findsWhatIsBrought(env) {
  if (process.platform !== 'darwin') return env
  const had = (env.PATH ?? '').split(delimiter).filter(Boolean)
  return { ...env, PATH: [...BROUGHT_TO_A_MAC.filter((folder) => !had.includes(folder)), ...had].join(delimiter) }
}

function serves(env) {
  let said = ''
  const run = spawn(pinax, isHidden ? ['web', HIDDEN] : ['web'], {
    env: findsWhatIsBrought(env),
    stdio: ['ignore', 'pipe', 'pipe'],
  })
  server = { run, address: null, isInterrupted: false }
  const hears = (words) => (said = (said + words).slice(-MOST_SAID))
  run.stderr.on('data', hears)
  createInterface({ input: run.stdout }).on('line', (line) => {
    if (!ADDRESS.test(line) || server.address) return
    server.address = line
    goesTo(window?.loadURL(isUpdated ? line.replace('/#', '/computer#') : line))
    isUpdated = false
    isHidden = false
  })
  run.on('error', (why) => hears(why.message))
  run.on('close', () => {
    const { address, isInterrupted } = server
    const title = address ? 'Pinax has stopped' : 'Pinax did not start'
    server = null
    if (!window) app.quit()
    else if (isInterrupted) start()
    else says(title, said.trim() ? 'This is what it said:' : 'It did not say why.', said.trim())
  })
}

// A page that another takes the place of before it came is no failure.
const goesTo = (page) => page?.catch(() => {})
const says = (...words) => {
  last = words
  const [title, text = '', said = ''] = words
  goesTo(window?.loadFile('says.html', { query: { title, text, said } }))
}

function interrupts() {
  if (!server.isInterrupted) server.run.kill('SIGINT')
  server.isInterrupted = true
}

function comesToTheFront() {
  if (window) {
    if (window.isMinimized()) window.restore()
    window.show()
    window.focus()
  } else if (server?.isInterrupted) {
    opens()
    says('Pinax is starting')
  }
}

const isOurs = (url) => server?.address && new URL(url).origin === new URL(server.address).origin

function goesElsewhere(url) {
  if (OPENED_ELSEWHERE.includes(new URL(url).protocol)) shell.openExternal(url)
}

function goes(event) {
  if (isOurs(event.url)) return
  event.preventDefault()
  if (new URL(event.url).protocol === AGAIN && !server && !asked) start()
  else if (event.isMainFrame) goesElsewhere(event.url)
}

// The page is given the path a person chose and nothing else, and no other page or frame is answered.
function answersOurPage(asked, shows) {
  ipcMain.handle(asked, async ({ senderFrame }, name) => {
    if (!window || !senderFrame || senderFrame !== window.webContents.mainFrame || !isOurs(senderFrame.url)) return null
    return shows(window, name)
  })
}

async function asksForAFolder(over) {
  const { canceled, filePaths } = await dialog.showOpenDialog(over, {
    title: 'Choose a folder for your brain',
    message: 'Choose a folder for your brain',
    defaultPath: app.getPath('home'),
    properties: ['openDirectory', 'createDirectory'],
  })
  return canceled ? null : (filePaths[0] ?? null)
}

async function asksWhereToSave(over, name) {
  const { canceled, filePath } = await dialog.showSaveDialog(over, {
    title: 'Save a copy of your key',
    message: 'Save a copy of your key',
    defaultPath: join(app.getPath('home'), basename(String(name))),
    properties: ['createDirectory', 'showOverwriteConfirmation'],
  })
  return canceled ? null : filePath || null
}

// It is answered only when the app stays, because the person keeps a page open for its words.
const asksToStartAgain = (_, isHidden) =>
  new Promise((then) => {
    leaving = { stays: () => then(false), with: isHidden === true ? [UPDATED, HIDDEN] : [UPDATED] }
    app.quit()
  })

function placed() {
  try {
    const { isMaximized, ...bounds } = JSON.parse(readFileSync(join(home, KEPT), 'utf8'))
    const { workArea } = screen.getDisplayMatching(bounds)
    const isOnAScreen =
      bounds.x < workArea.x + workArea.width &&
      bounds.x + bounds.width > workArea.x &&
      bounds.y < workArea.y + workArea.height &&
      bounds.y + bounds.height > workArea.y
    return isOnAScreen
      ? { isMaximized, bounds }
      : { isMaximized, bounds: { width: bounds.width, height: bounds.height } }
  } catch {
    return { bounds: { width: 1280, height: 860 } }
  }
}

function opens() {
  const { bounds, isMaximized } = placed()
  // A partition with no `persist:` in its name is held in memory alone, whatever the page keeps.
  const held = session.fromPartition('pinax')
  held.setPermissionRequestHandler((_, asked, answer) => answer(ASKED_FOR_BY_A_SESSION.includes(asked)))
  held.setPermissionCheckHandler((_, asked) => ASKED_FOR_BY_A_SESSION.includes(asked))
  held.on('will-download', (event) => event.preventDefault())
  window = new BrowserWindow({
    ...bounds,
    show: false,
    webPreferences: { session: held, sandbox: true, spellcheck: false, preload: join(__dirname, 'asks.js') },
  })
  // On Linux a window is drawn a few pixels larger than it was asked for: kept as drawn, it would grow at each start.
  const drawn = window.getNormalBounds()
  window.setMenuBarVisibility(false)
  if (isMaximized) window.maximize()
  // Now and then a hidden window is never said to be ready, though its page has loaded: it is shown then too.
  const shows = () => window?.isVisible() || window?.show()
  window.once('ready-to-show', shows)
  window.webContents.once('did-finish-load', shows)
  window.on('close', () => {
    const now = window.getNormalBounds()
    const kept = Object.entries(now).map(([side, at]) => [side, at - drawn[side] + (bounds[side] ?? drawn[side])])
    writeFileSync(join(home, KEPT), JSON.stringify({ ...Object.fromEntries(kept), isMaximized: window.isMaximized() }))
  })
  window.on('closed', () => (window = null))
  const page = window.webContents
  page.on('will-frame-navigate', goes)
  page.on('will-redirect', goes)
  page.setWindowOpenHandler(({ url }) => {
    if (isOurs(url)) goesTo(page.loadURL(url))
    else goesElsewhere(url)
    return { action: 'deny' }
  })
  page.on('will-prevent-unload', (event) => {
    const asked = {
      title: 'Not kept yet',
      message: server
        ? 'What you wrote is not kept yet.'
        : 'Pinax has stopped, and what you wrote is not kept yet. Keep the page open to copy it, then load the page again to start Pinax.',
      buttons: ['Keep the page open', 'Leave it'],
      defaultId: 0,
      cancelId: 0,
    }
    if (dialog.showMessageBoxSync(window, asked) === 1) event.preventDefault()
    else {
      leaving?.stays()
      leaving = null
    }
  })
  // Loaded again once Pinax has stopped, a page kept open for its words is nowhere: what was said then is said again.
  page.on('did-fail-load', (_, code, why, url, isMainFrame) => {
    if (isMainFrame && !server && why !== 'ERR_ABORTED') says(...last)
  })
  page.on('render-process-gone', () => server?.run.kill('SIGINT'))
}

function keys() {
  const window = {
    label: 'Window',
    submenu: [
      { role: 'close' },
      { role: 'reload' },
      { role: 'zoomIn' },
      { role: 'zoomIn', accelerator: 'CommandOrControl+=', visible: false, acceleratorWorksWhenHidden: true },
      { role: 'zoomOut' },
      { role: 'resetZoom' },
    ],
  }
  return Menu.buildFromTemplate(
    process.platform === 'darwin' ? [{ role: 'appMenu' }, { role: 'editMenu' }, window] : [window],
  )
}

if (app.requestSingleInstanceLock()) {
  keepsItsWindowAlone()
  app.on('quit', () => {
    app.releaseSingleInstanceLock()
    const as = process.argv.slice(1).filter((one) => one !== UPDATED && one !== HIDDEN)
    if (leaving) app.relaunch({ args: [...as, ...leaving.with] })
    for (const { pid } of app.getAppMetrics()) if (pid !== process.pid) ends(pid)
    keepsItsWindowAlone()
    process.reallyExit(0)
  })
  app.on('second-instance', comesToTheFront)
  app.on('activate', comesToTheFront)
  app.on('session-created', (made) => made.setSpellCheckerEnabled(false))
  app.on('will-quit', (event) => {
    if (asked) ends(-asked.pid)
    if (!server) return
    event.preventDefault()
    interrupts()
  })
  app.whenReady().then(() => {
    Menu.setApplicationMenu(keys())
    answersOurPage('folder', asksForAFolder)
    answersOurPage('file', asksWhereToSave)
    answersOurPage('starts again', asksToStartAgain)
    opens()
    start()
  })
} else {
  app.quit()
}
