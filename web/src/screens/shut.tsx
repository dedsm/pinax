import type { Shut } from '../opening'
import { UnlinkIcon } from '../ui'
import { NoPage } from './closed'

const AGAIN = 'Stop `pinax web`, run it again, and open the new address it prints.'

export const WHY: Record<Shut, { title: string; says: string }> = {
  used: {
    title: 'This address was already used',
    says: `Each address opens Pinax once, so nobody else can reuse it. ${AGAIN}`,
  },
  'no key': { title: 'This address does not open Pinax', says: `Its key is missing. ${AGAIN}` },
  ended: { title: 'This page is from an earlier run', says: `The run that opened it has ended. ${AGAIN}` },
  silent: {
    title: 'Pinax has stopped',
    says: 'It does not answer. Run `pinax web` again and open the address it prints.',
  },
}

export const ShutScreen = ({ why }: { why: Shut }) => <NoPage {...WHY[why]} icon={<UnlinkIcon size={24} />} />
