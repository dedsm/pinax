import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './app'
import { open } from './opening'
import { Ground } from './ui'

const root = document.getElementById('root')
if (!root) throw new Error('index.html holds no root')

open()

createRoot(root).render(
  <StrictMode>
    <Ground>
      <App />
    </Ground>
  </StrictMode>,
)
