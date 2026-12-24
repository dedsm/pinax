import { StrictMode, Suspense } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './app'
import { open } from './opening'
import { Ground, Spinner } from './ui'

const root = document.getElementById('root')
if (!root) throw new Error('index.html holds no root')

const opened = open()

createRoot(root).render(
  <StrictMode>
    <Ground>
      <Suspense fallback={<Spinner />}>
        <App opened={opened} />
      </Suspense>
    </Ground>
  </StrictMode>,
)
