import { desktop } from '../../desktop'
import { COMPUTER } from '../../shared/address'
import { addressNow, go, goOnAt, readAgainAt, visitsSeen } from '../../shared/opening/opening'
import { isUpdated, restarts, updates } from './asks'

let isUnderWay = false
const followers = new Set<() => void>()

export const onUpdate = (changed: () => void) => {
  followers.add(changed)
  return () => void followers.delete(changed)
}

export const isUpdating = () => isUnderWay

function turn(underWay: boolean) {
  isUnderWay = underWay
  followers.forEach((tell) => tell())
}

async function isInPlace() {
  let said = await updates()
  while (said === null) said = await isUpdated()
  return said.in_place
}

async function isLeft() {
  const app = desktop()?.startsAgain
  if (app) return app(visitsSeen().isHidden === true)
  const { address } = await restarts()
  return goOnAt(address)
}

export async function update() {
  if (addressNow() !== COMPUTER) go(COMPUTER)
  if (isUnderWay) return
  turn(true)
  try {
    if ((await isInPlace()) && (await isLeft())) return
  } catch {
    await readAgainAt(COMPUTER)
  }
  turn(false)
}
