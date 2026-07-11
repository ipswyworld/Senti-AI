// senti_control_centre/src/hooks/useVoiceOutput.ts
//
// Open Items #1: Voice interface — real text-to-speech via the
// browser's native `speechSynthesis` API, the output-side counterpart
// to useVoiceInput.ts's real speech-to-text. Same rationale: genuinely
// functional today with zero backend/API-key dependency, rather than a
// hollow server endpoint with no real TTS engine behind it.

import { useState, useCallback, useEffect } from 'react';

export function useVoiceOutput() {
  const [speaking, setSpeaking] = useState(false);
  const supported = typeof window !== 'undefined' && 'speechSynthesis' in window;

  const speak = useCallback((text: string) => {
    if (!supported || !text.trim()) return;
    window.speechSynthesis.cancel(); // don't queue behind a stale utterance
    const utterance = new SpeechSynthesisUtterance(text);
    utterance.lang = navigator.language || 'en-US';
    utterance.onstart = () => setSpeaking(true);
    utterance.onend = () => setSpeaking(false);
    utterance.onerror = () => setSpeaking(false);
    window.speechSynthesis.speak(utterance);
  }, [supported]);

  const cancel = useCallback(() => {
    if (supported) window.speechSynthesis.cancel();
    setSpeaking(false);
  }, [supported]);

  // Stop any in-flight speech if the component using this hook unmounts
  // (e.g. the Command Palette closes mid-sentence).
  useEffect(() => () => { if (supported) window.speechSynthesis.cancel(); }, [supported]);

  return { supported, speaking, speak, cancel };
}
