const TOKEN = 'pinax.token'

export const keptToken = () => sessionStorage.getItem(TOKEN)

export const keepToken = (token: string) => sessionStorage.setItem(TOKEN, token)
