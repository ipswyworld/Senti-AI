import React, { createContext, useCallback, useContext, useRef, useState } from 'react';
import { IconCheck, IconX, IconAlertTriangle, IconInfoCircle } from '@tabler/icons-react';

// Real toast system, replacing the old prototype's raw browser alert().
// No dependency added - this is a small, self-contained context + portal-
// free stack (fixed position, top-right), which is enough for this app's
// needs without pulling in a toast library.

const ToastContext = createContext(null);

const ICONS = {
  success: IconCheck,
  error:   IconAlertTriangle,
  info:    IconInfoCircle,
};

const TONE_CLASSES = {
  success: 'bg-white border-primary-200 text-primary-900',
  error:   'bg-white border-red-200 text-red-900',
  info:    'bg-white border-primary-100 text-text',
};

const ICON_TONE = {
  success: 'text-primary-600 bg-primary-50',
  error:   'text-red-600 bg-red-50',
  info:    'text-primary-600 bg-primary-50',
};

let idCounter = 0;

export function ToastProvider({ children }) {
  const [toasts, setToasts] = useState([]);
  const timers = useRef({});

  const dismiss = useCallback((id) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
    if (timers.current[id]) {
      clearTimeout(timers.current[id]);
      delete timers.current[id];
    }
  }, []);

  const push = useCallback((message, { tone = 'info', duration = 5000 } = {}) => {
    const id = ++idCounter;
    setToasts((prev) => [...prev, { id, message, tone }]);
    if (duration > 0) {
      timers.current[id] = setTimeout(() => dismiss(id), duration);
    }
    return id;
  }, [dismiss]);

  const api = {
    push,
    dismiss,
    success: (msg, opts) => push(msg, { ...opts, tone: 'success' }),
    error:   (msg, opts) => push(msg, { ...opts, tone: 'error', duration: opts?.duration ?? 7000 }),
    info:    (msg, opts) => push(msg, { ...opts, tone: 'info' }),
  };

  return (
    <ToastContext.Provider value={api}>
      {children}
      <div
        className="fixed top-4 right-4 z-toast flex flex-col gap-2 w-[min(360px,calc(100vw-2rem))]"
        role="region"
        aria-live="polite"
        aria-label="Notifications"
      >
        {toasts.map((t) => {
          const Icon = ICONS[t.tone] ?? IconInfoCircle;
          return (
            <div
              key={t.id}
              role={t.tone === 'error' ? 'alert' : 'status'}
              className={`flex items-start gap-3 p-3.5 rounded-2xl border shadow-elevated animate-slide-up ${TONE_CLASSES[t.tone]}`}
            >
              <span className={`flex-none w-7 h-7 rounded-full flex items-center justify-center ${ICON_TONE[t.tone]}`}>
                <Icon size={15} stroke={2.25} />
              </span>
              <p className="flex-1 text-sm leading-snug pt-0.5">{t.message}</p>
              <button
                type="button"
                onClick={() => dismiss(t.id)}
                aria-label="Dismiss notification"
                className="flex-none text-textMuted hover:text-text transition-colors rounded-lg p-1 -m-1"
              >
                <IconX size={14} />
              </button>
            </div>
          );
        })}
      </div>
    </ToastContext.Provider>
  );
}

export function useToast() {
  const ctx = useContext(ToastContext);
  if (!ctx) throw new Error('useToast must be used inside a ToastProvider');
  return ctx;
}
