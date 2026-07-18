import React from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import { ToastProvider } from './components/Toast';
import AuthGate from './components/AuthGate';
import AppLayout from './layouts/AppLayout';
import SettingsLayout from './layouts/SettingsLayout';
import Login from './pages/Login';
import Register from './pages/Register';
import Dashboard from './pages/Dashboard';
import Chat from './pages/Chat';
import Calculators from './pages/Calculators';
import Currency from './pages/Currency';
import Onboarding from './pages/Onboarding';
import ProfileSection from './pages/settings/ProfileSection';
import PersonalizationSection from './pages/settings/PersonalizationSection';
import MemorySection from './pages/settings/MemorySection';
import SecuritySection from './pages/settings/SecuritySection';
import NotificationsSection from './pages/settings/NotificationsSection';
import AppearanceSection from './pages/settings/AppearanceSection';

export default function App() {
  return (
    <ToastProvider>
      <BrowserRouter>
        <Routes>
          <Route path="/login" element={<Login />} />
          <Route path="/register" element={<Register />} />

          <Route element={<AuthGate />}>
            {/* Real onboarding, shown once right after signup (see
                Register.jsx's real hasOnboarded flag) - a full-page flow
                like the settings overlay, not part of the sidebar shell. */}
            <Route path="onboarding" element={<Onboarding />} />

            {/* Settings is a full-page overlay surface (its own header +
                close button), not part of the sidebar shell - matches
                the ChatGPT/Claude account-settings pattern. */}
            <Route path="settings" element={<SettingsLayout />}>
              <Route index element={<Navigate to="profile" replace />} />
              <Route path="profile" element={<ProfileSection />} />
              <Route path="personalization" element={<PersonalizationSection />} />
              <Route path="memory" element={<MemorySection />} />
              <Route path="security" element={<SecuritySection />} />
              <Route path="notifications" element={<NotificationsSection />} />
              <Route path="appearance" element={<AppearanceSection />} />
            </Route>

            <Route element={<AppLayout />}>
              <Route index element={<Dashboard />} />
              <Route path="chat" element={<Chat />} />
              <Route path="chat/:threadId" element={<Chat />} />
              <Route path="calculators" element={<Calculators />} />
              <Route path="currency" element={<Currency />} />
              <Route path="profile" element={<Navigate to="/settings/profile" replace />} />
            </Route>
          </Route>

          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </BrowserRouter>
    </ToastProvider>
  );
}
