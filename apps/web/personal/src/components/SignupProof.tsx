// Sign-up proof read by core/api/src/trust/mod.rs: a honeypot field people never see, and Cloudflare Turnstile when
// VITE_TURNSTILE_SITE_KEY is set (without the key nothing is loaded from Cloudflare).
// The same component is in apps/web/business/src/components/SignupProof.
import React, { useEffect, useRef } from 'react';

const SITE_KEY = import.meta.env.VITE_TURNSTILE_SITE_KEY;
const SCRIPT = 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit';

let loading: Promise<Window['turnstile']> | undefined;
function loadTurnstile() {
  loading ??= new Promise((resolve, reject) => {
    const s = document.createElement('script');
    s.src = SCRIPT;
    s.async = true;
    s.onload = () => resolve(window.turnstile);
    s.onerror = () => { loading = undefined; reject(new Error('Turnstile did not load')); };
    document.head.appendChild(s);
  });
  return loading;
}

export default function SignupProof({ website, onWebsite, onToken }: {
  website: string;
  onWebsite: (value: string) => void;
  onToken: (token: string) => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const report = useRef(onToken);
  report.current = onToken;

  useEffect(() => {
    if (!SITE_KEY) return undefined;
    let id: string | undefined;
    let gone = false;
    loadTurnstile()
      .then((t) => {
        if (gone || !t || !box.current) return;
        id = t.render(box.current, {
          sitekey: SITE_KEY,
          callback: (token: string) => report.current(token),
          'expired-callback': () => report.current(''),
        });
      })
      // The server decides whether a check was needed and says so.
      .catch(() => {});
    return () => { gone = true; if (id !== undefined) window.turnstile?.remove(id); };
  }, []);

  return (
    <>
      <div aria-hidden="true" style={{ position: 'absolute', left: '-10000px', width: 1, height: 1, overflow: 'hidden' }}>
        <label>Website<input type="text" name="website" tabIndex={-1} autoComplete="off" value={website} onChange={(e) => onWebsite(e.target.value)} /></label>
      </div>
      {SITE_KEY && <div ref={box} />}
    </>
  );
}
