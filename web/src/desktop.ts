interface Desktop {
  folder: () => Promise<string | null>
  file: (name: string) => Promise<string | null>
}

declare global {
  interface Window {
    pinaxApp?: Desktop
  }
}

// D-102
export const desktop = () => window.pinaxApp ?? null
