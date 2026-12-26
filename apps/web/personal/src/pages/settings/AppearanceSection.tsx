import React from 'react';
import { IconSun, IconMoon, IconDeviceDesktop, IconCheck, type Icon } from '@tabler/icons-react';
import useThemeStore, { type Theme } from '../../store/useThemeStore';

const OPTIONS: { value: Theme; label: string; desc: string; icon: Icon }[] = [
  { value: 'light', label: 'Light', desc: 'Always use the light theme', icon: IconSun },
  { value: 'dark', label: 'Dark', desc: 'Always use the dark theme', icon: IconMoon },
  { value: 'system', label: 'System', desc: 'Match your device setting', icon: IconDeviceDesktop },
];

export default function AppearanceSection() {
  const theme = useThemeStore((s) => s.theme);
  const setTheme = useThemeStore((s) => s.setTheme);

  return (
    <div className="max-w-lg">
      <h2 className="text-base font-semibold text-text mb-1">Appearance</h2>
      <p className="text-sm text-textMuted mb-5">Choose how Senti looks on this device.</p>

      <div className="card-bezel divide-y divide-borderMuted">
        {OPTIONS.map(({ value, label, desc, icon: OptionIcon }) => {
          const active = theme === value;
          return (
            <button
              key={value}
              type="button"
              onClick={() => setTheme(value)}
              className="w-full flex items-center gap-3.5 p-3.5 text-left hover:bg-sidebar transition-colors"
            >
              <div
                className={`flex-none w-9 h-9 rounded-lg flex items-center justify-center ${
                  active ? 'bg-primary/10 text-primary' : 'bg-sidebar text-textMuted'
                }`}
              >
                <OptionIcon size={18} stroke={1.9} />
              </div>
              <div className="min-w-0 flex-1">
                <p className="text-sm font-medium text-text">{label}</p>
                <p className="text-xs text-textMuted mt-0.5">{desc}</p>
              </div>
              {active && (
                <span className="flex-none w-5 h-5 rounded-full bg-primary text-onPrimary flex items-center justify-center">
                  <IconCheck size={13} stroke={2.5} />
                </span>
              )}
            </button>
          );
        })}
      </div>

      <p className="text-xs text-textFaint mt-4">
        Saved on this device only. System follows your OS's light/dark setting automatically.
      </p>
    </div>
  );
}
