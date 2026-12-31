const picker = document.createElement('input')
picker.type = 'file'

// D-103
export const chosenFile = () =>
  new Promise<File | null>((gives) => {
    picker.value = ''
    picker.onchange = () => gives(picker.files?.[0] ?? null)
    picker.oncancel = () => gives(null)
    picker.click()
  })
