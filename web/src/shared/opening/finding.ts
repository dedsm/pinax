import { createContext } from 'react'

export const Finding = createContext<(() => void) | null>(null)
