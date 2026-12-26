import React, { useEffect, useRef, useState } from 'react';

// Honest scoping note (this is not real backend streaming): core/api's
// InferenceClient trait (core/src/ports/inference_client.rs) returns
// fully-resolved responses only - every method is a plain async fn
// returning a whole Result<T>, no Stream<Item=...> anywhere in the
// trait, confirmed by direct reading before building this. Real token-
// level SSE streaming would mean adding a new trait method implemented
// by both HttpInferenceClient and StubInferenceClient, a new Axum SSE
// route, and reworking this whole page's message state to append
// incrementally - a real, larger, separate architecture change, not
// something to fake here. What this component does instead: the full
// response has already arrived in one request, and reveals it via a
// fast word-by-word animation so it *feels* closer to the reference
// products while the network model stays exactly what it is (one
// request, one response). Respects prefers-reduced-motion by skipping
// straight to the full text.
export default function RevealText({ text, active, className, as: Tag = 'p' }: {
  text: string;
  active: boolean;
  className?: string;
  as?: 'p' | 'span' | 'div';
}) {
  const prefersReducedMotion = useRef(
    typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  ).current;

  const words = useRef(text.split(/(\s+)/)).current;
  const [count, setCount] = useState(active && !prefersReducedMotion ? 0 : words.length);

  useEffect(() => {
    if (!active || prefersReducedMotion) { setCount(words.length); return undefined; }
    setCount(0);
    let i = 0;
    const id = setInterval(() => {
      i += 2; // 2 tokens (word+following whitespace) per tick - fast, not a typewriter crawl
      setCount(Math.min(i, words.length));
      if (i >= words.length) clearInterval(id);
    }, 18);
    return () => clearInterval(id);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [text, active]);

  return <Tag className={className}>{words.slice(0, count).join('')}</Tag>;
}
