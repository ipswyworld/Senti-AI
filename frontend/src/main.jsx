import React from 'react'
import ReactDOM from 'react-dom/client'
import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import './index.css'

// Personal/Business
import AppShell from './app-personal-business/layout/AppShell'
import ChatContainer from './app-personal-business/chat/ChatContainer'
import GoalsPage from './app-personal-business/pages/GoalsPage'
import ProjectsPage from './app-personal-business/pages/ProjectsPage'
import MemoryPage from './app-personal-business/pages/MemoryPage'
import FilesPage from './app-personal-business/pages/FilesPage'
import SettingsPage from './app-personal-business/pages/SettingsPage'

// Institutional
import InstAppShell from './app-institutional/layout/InstAppShell'
import RiskCockpit from './app-institutional/pages/RiskCockpit'
import TradeHistory from './app-institutional/pages/TradeHistory'
import PortfolioAccounts from './app-institutional/pages/PortfolioAccounts'
import AuditLogs from './app-institutional/pages/AuditLogs'
import ApprovalQueue from './app-institutional/pages/ApprovalQueue'
import CompliancePanel from './app-institutional/pages/CompliancePanel'
import { CreditScoring } from './apps/institutional/views/credit/CreditScoring'
import { ArrearsBoard }  from './apps/institutional/views/credit/ArrearsBoard'
import { Member360 }     from './apps/institutional/views/credit/Member360'

import LandingPage from './pages/LandingPage'
import LoginPage from './pages/LoginPage'
import InstitutionalLoginPage from './pages/InstitutionalLoginPage'
import { AdminPage } from './pages/AdminPage'
import InstitutionalAdminPortal from '../apps/institutional-admin/App'
import { useAuthStore } from './store/authStore'

const queryClient = new QueryClient()

function ProtectedRoute({ children }) {
  const { isAuthenticated } = useAuthStore()
  return isAuthenticated ? children : <Navigate to="/login" />
}

function InstitutionalProtectedRoute({ children }) {
  const { isAuthenticated, user } = useAuthStore()
  return (isAuthenticated && user?.user_type === 'institutional') ? children : <Navigate to="/login/institutional" />
}

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <Routes>
          <Route path="/" element={<LandingPage />} />
          <Route path="/login" element={<LoginPage />} />
          <Route path="/login/institutional" element={<InstitutionalLoginPage />} />
          
          <Route path="/institutional-admin" element={
            <InstitutionalProtectedRoute>
              <InstitutionalAdminPortal />
            </InstitutionalProtectedRoute>
          } />

          {/* Institutional Routes */}
          <Route path="/institutional" element={
            <InstitutionalProtectedRoute>
              <InstAppShell />
            </InstitutionalProtectedRoute>
          }>
            <Route index element={<RiskCockpit />} />
            <Route path="risk" element={<RiskCockpit />} />
            <Route path="history" element={<RiskCockpit />} />
            <Route path="trades" element={<TradeHistory />} />
            <Route path="accounts" element={<PortfolioAccounts />} />
            <Route path="logs" element={<AuditLogs />} />
            <Route path="audit" element={<AuditLogs />} />
            <Route path="approvals" element={<ApprovalQueue />} />
            <Route path="compliance" element={<CompliancePanel />} />
            <Route path="loans" element={<RiskCockpit />} />
            <Route path="guarantors" element={<RiskCockpit />} />
            <Route path="claims" element={<RiskCockpit />} />
            <Route path="credit/score" element={<CreditScoring />} />
            <Route path="credit/arrears" element={<ArrearsBoard />} />
            <Route path="credit/360" element={<Member360 />} />
            <Route path="settings" element={<SettingsPage />} />
            <Route path="*" element={<Navigate to="/institutional" replace />} />
          </Route>

          {/* Personal/Business Routes */}
          <Route path="/app" element={<Navigate to="/chat" replace />} />
          <Route path="/*" element={
            <ProtectedRoute>
              <AppShell>
                <Routes>
                  <Route path="/chat" element={<ChatContainer />} />
                  <Route path="/chat/:id" element={<ChatContainer />} />
                  <Route path="/goals" element={<GoalsPage />} />
                  <Route path="/projects" element={<ProjectsPage />} />
                  <Route path="/memory" element={<MemoryPage />} />
                  <Route path="/files" element={<FilesPage />} />
                  <Route path="/settings" element={<SettingsPage />} />
                  <Route path="*" element={<Navigate to="/chat" replace />} />
                </Routes>
              </AppShell>
            </ProtectedRoute>
          } />
        </Routes>
      </BrowserRouter>
    </QueryClientProvider>
  )
}

ReactDOM.createRoot(document.getElementById('root')).render(<App />)
