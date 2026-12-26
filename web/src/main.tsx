import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App, start } from './app'
import { Ground } from './ui'

const root = document.getElementById('root')
if (!root) throw new Error('index.html holds no root')

start()

createRoot(root).render(
  <StrictMode>
    <Ground>
      <App />
    </Ground>
  </StrictMode>,
)
