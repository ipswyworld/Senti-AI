import React from 'react';
import { NavLink, Outlet, useNavigate } from 'react-router-dom';
import {
  IconUserCircle,
  IconSparkles,
  IconBrain,
  IconShieldLock,
  IconBell,
  IconPalette,
  IconX,
} from '@tabler/icons-react';

const SECTIONS = [
  { to: '/settings/profile',         label: 'Profile',         icon: IconUserCircle },
  { to: '/settings/personalization', label: 'Personalization', icon: IconSparkles },
  { to: '/settings/memory',          label: 'Memory',          icon: IconBrain },
  { to: '/settings/security',        label: 'Security',        icon: IconShieldLock },
  { to: '/settings/notifications',   label: 'Notifications',   icon: IconBell },
  { to: '/settings/appearance',      label: 'Appearance',      icon: IconPalette },
];

export default function SettingsLayout() {
  const navigate = useNavigate();

  return (
    <div className="min-h-dvh flex flex-col bg-background">
      <header className="h-14 flex-none flex items-center justify-between px-4 sm:px-6 border-b border-borderMuted bg-white">
        <h1 className="text-sm font-semibold text-text">Settings</h1>
        <button
          type="button"
          onClick={() => navigate(-1)}
          aria-label="Close settings"
          className="p-1.5 -mr-1.5 rounded-lg text-textMuted hover:bg-sidebar hover:text-text transition-colors"
        >
          <IconX size={19} />
        </button>
      </header>

      <div className="flex-1 flex flex-col md:flex-row max-w-4xl w-full mx-auto md:py-8">
        <nav
          aria-label="Settings sections"
          className="flex md:flex-col gap-1 overflow-x-auto md:overflow-visible px-4 py-3 md:py-0 md:px-0 md:w-52 flex-none scrollbar-hidden"
        >
          {SECTIONS.map(({ to, label, icon: Icon }) => (
            <NavLink
              key={to}
              to={to}
              className={({ isActive }) =>
                `flex-none md:flex-1 flex items-center gap-2.5 px-3 py-2 rounded-lg text-[13px] font-medium whitespace-nowrap transition-colors ${
                  isActive ? 'bg-sidebar-active text-primary-dark' : 'text-textMuted hover:bg-sidebar hover:text-text'
                }`
              }
            >
              <Icon size={16} stroke={1.9} />
              {label}
            </NavLink>
          ))}
        </nav>

        <div className="flex-1 min-w-0 px-4 sm:px-6 md:px-8 py-5 md:py-0">
          <Outlet />
        </div>
      </div>
    </div>
  );
}
