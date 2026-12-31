import { inWords } from '../../shared/text/words'
import { type Connections, type Stand, connectedIn, namesOf, standOf } from '../start'

export { type Connections, connectedIn }

const REMINDERS = 'the reminders'

const isOne = (names: string[]) => names.length === 1

const inASentence = (parts: string[]) => {
  const said = parts.filter((part) => part !== '').join(', and ')
  return said === '' ? '' : `${said.charAt(0).toUpperCase()}${said.slice(1)}.`
}

const allOf = (now: Connections, stand: Stand) => [
  ...namesOf(now, stand),
  ...(standOf(now.reminders) === stand ? [REMINDERS] : []),
]

export const isOfHomeManager = (now: Connections) =>
  allOf(now, 'configured').length > 0 && allOf(now, 'connected').length === 0 && allOf(now, 'offered').length === 0

function connected(now: Connections) {
  const agents = namesOf(now, 'connected')
  return inASentence([
    agents.length > 0 ? `${inWords(agents)} ${isOne(agents) ? 'knows' : 'know'} your brain` : '',
    now.reminders === 'connected'
      ? `this computer looks every ${now.every_minutes} minutes whether something is due`
      : '',
  ])
}

function offered(now: Connections) {
  const agents = namesOf(now, 'offered')
  return inASentence([
    agents.length > 0 ? `${inWords(agents)} can learn to use your brain` : '',
    now.reminders === 'offered' ? 'this computer can show reminders' : '',
  ])
}

function configured(now: Connections) {
  const names = allOf(now, 'configured')
  if (names.length === 0) return ''
  if (isOfHomeManager(now))
    return `${connectedIn(now)}. You change ${isOne(names) ? 'it' : 'them'} in your configuration.`
  return `Home Manager connected ${inWords(names)}: you change that in your configuration.`
}

function left(now: Connections) {
  const names = allOf(now, 'left')
  return names.length > 0
    ? `Pinax leaves what is there for ${inWords(names)} as it is, and \`pinax setup\` says why.`
    : ''
}

const ofAnother = (now: Connections) =>
  now.reminds_of !== null && ['connected', 'configured'].includes(standOf(now.reminders))
    ? `The reminders are of the brain in ${now.reminds_of}, not of this one.`
    : ''

export const saysOf = (now: Connections) =>
  [
    connectedIn(now) === null ? 'Nothing yet.' : '',
    connected(now),
    offered(now),
    configured(now),
    left(now),
    ofAnother(now),
  ]
    .filter((said) => said !== '')
    .join(' ')
