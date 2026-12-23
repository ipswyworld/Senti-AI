// apps/web/personal/src/components/blocks/TradingViewWidget.tsx
//
// Real TradingView "Advanced Real-Time Chart" embed - the free public
// widget (https://s3.tradingview.com/tv.js) that any website can embed
// with no key/license, distinct from TradingView's paid/licensed
// "Charting Library" npm package (which requires a signed license we
// don't have yet). This is used for `chart_style === 'financial'` blocks
// that carry a real `symbol` (see ui/web/types.ts ChartBlockData.symbol).
//
// NOTE: the s3.tradingview.com/tv.js URL is the long-standing public
// embed script TradingView documents for its widgets; spot-check against
// https://www.tradingview.com/widget/advanced-chart/ if this ever stops
// loading.

import { useEffect, useRef, useState, useId } from 'react';

const SCRIPT_SRC = 'https://s3.tradingview.com/tv.js';
const SCRIPT_LOAD_TIMEOUT_MS = 8000;

let scriptLoadPromise: Promise<void> | null = null;

function loadTradingViewScript() {
  if (typeof window !== 'undefined' && window.TradingView) {
    return Promise.resolve();
  }
  if (scriptLoadPromise) return scriptLoadPromise;

  scriptLoadPromise = new Promise<void>((resolve, reject) => {
    const existing = document.querySelector(`script[src="${SCRIPT_SRC}"]`);
    if (existing) {
      if (window.TradingView) {
        resolve();
        return;
      }
      existing.addEventListener('load', () => resolve());
      existing.addEventListener('error', () => reject(new Error('tv.js failed to load')));
      return;
    }

    const script = document.createElement('script');
    script.src = SCRIPT_SRC;
    script.async = true;
    script.onload = () => resolve();
    script.onerror = () => reject(new Error('tv.js failed to load'));
    document.head.appendChild(script);
  });

  return scriptLoadPromise;
}

function FinancialPlaceholder() {
  return (
    <div className="text-[12.5px] text-textFaint py-6 text-center">
      Financial candlestick charts aren't wired up yet — coming soon.
    </div>
  );
}

export default function TradingViewWidget({ symbol, height = 320 }: { symbol?: string; height?: number }) {
  const reactId = useId().replace(/[:]/g, '_');
  const containerId = `tv-chart-${reactId}`;
  const containerRef = useRef<HTMLDivElement>(null);
  const widgetRef = useRef<unknown>(null);
  const [status, setStatus] = useState(symbol ? 'loading' : 'no-symbol');

  useEffect(() => {
    if (!symbol) {
      setStatus('no-symbol');
      return undefined;
    }

    let cancelled = false;
    let timeoutId: ReturnType<typeof setTimeout> | undefined;

    setStatus('loading');

    loadTradingViewScript()
      .then(() => {
        if (cancelled || !containerRef.current || !window.TradingView) return;
        clearTimeout(timeoutId);

        const isDark = document.documentElement.classList.contains('dark');

        try {
          widgetRef.current = new window.TradingView.widget({
            container_id: containerId,
            autosize: true,
            symbol,
            interval: 'D',
            timezone: 'Etc/UTC',
            theme: isDark ? 'dark' : 'light',
            style: '1',
            locale: 'en',
            enable_publishing: false,
            allow_symbol_change: false,
            hide_top_toolbar: false,
            hide_legend: false,
            save_image: false,
          });
          setStatus('ready');
        } catch {
          if (!cancelled) setStatus('error');
        }
      })
      .catch(() => {
        if (!cancelled) setStatus('error');
      });

    timeoutId = setTimeout(() => {
      if (!cancelled) setStatus((s) => (s === 'loading' ? 'error' : s));
    }, SCRIPT_LOAD_TIMEOUT_MS);

    return () => {
      cancelled = true;
      clearTimeout(timeoutId);
      widgetRef.current = null;
      if (containerRef.current) {
        containerRef.current.innerHTML = '';
      }
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [symbol, containerId]);

  if (!symbol || status === 'error') {
    return <FinancialPlaceholder />;
  }

  return (
    <div style={{ height }} className="relative w-full">
      {status === 'loading' && (
        <div className="absolute inset-0 flex items-center justify-center text-[12.5px] text-textFaint">
          Loading chart…
        </div>
      )}
      <div id={containerId} ref={containerRef} className="w-full h-full" />
    </div>
  );
}
