interface Desktop {
  folder: () => Promise<string | null>
  file: (name: string) => Promise<string | null>
  startsAgain?: (isHidden: boolean) => Promise<boolean>
}

declare global {
  interface Window {
    pinaxApp?: Desktop
  }
}

// D-102
export const desktop = () => window.pinaxApp ?? null
