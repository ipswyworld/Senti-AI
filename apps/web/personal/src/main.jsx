import React from 'react'
import ReactDOM from 'react-dom/client'
import { QueryClientProvider } from '@tanstack/react-query'
import App from './App.jsx'
import { queryClient } from './lib/queryClient.js'
import './index.css'
// Real theme application - imported here (not just from the Settings
// page) so its module-level side effect (applying the saved/system
// theme to <html> before first paint) always runs, avoiding a flash of
// the wrong theme regardless of which route loads first.
import './store/useThemeStore.js'

ReactDOM.createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <App />
    </QueryClientProvider>
  </React.StrictMode>,
)
