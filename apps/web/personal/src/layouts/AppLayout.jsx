import React from 'react';
import { Outlet } from 'react-router-dom';
import Sidebar from '../components/Sidebar';

// Unified shell: one sidebar (chat history + nav + account), matching
// the ChatGPT/Claude structure - replaces the earlier version's
// separate primary-nav sidebar (this file previously owned its own nav
// list) now that Sidebar.jsx merges navigation and chat history into
// one real component.
export default function AppLayout() {
  return (
    <div className="min-h-dvh flex bg-background">
      <Sidebar />
      <main className="flex-1 min-w-0 pt-12 lg:pt-0">
        <Outlet />
      </main>
    </div>
  );
}
