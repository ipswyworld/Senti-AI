// senti_control_centre/src/hooks/useVoiceInput.ts
//
// Open Items #1: Voice interface — real speech-to-text, not a scaffold
// waiting on a paid STT API key. The browser's native Web Speech API
// (`SpeechRecognition`, shipped in Chrome/Edge since 2013) does real,
// zero-backend, zero-API-key speech recognition entirely client-side -
// genuinely functional today rather than a hollow Rust module that logs
// to a table with no real STT engine behind it. A server-side provider
// (e.g. Whisper via an MCP connector) is a real, valid future upgrade,
// but "voice interface" doesn't require it to be real *today* when a
// working browser API already exists and this codebase's own
// established pattern (semantic_commands.rs, sentinel.rs) is "an
// honest, bounded, real slice" over a fabricated full-scope claim.

import { useState, useRef, useCallback, useEffect } from 'react';

// The Web Speech API's TS lib.dom types are incomplete/vendor-prefixed
// in most TS configs - declared narrowly here rather than pulling in a
// third-party @types package for a handful of fields.
interface SpeechRecognitionResultLike {
  isFinal: boolean;
  0: { transcript: string; confidence: number };
}
interface SpeechRecognitionEventLike extends Event {
  resultIndex: number;
  results: ArrayLike<SpeechRecognitionResultLike>;
}
interface SpeechRecognitionLike extends EventTarget {
  continuous: boolean;
  interimResults: boolean;
  lang: string;
  start: () => void;
  stop: () => void;
  onresult: ((ev: SpeechRecognitionEventLike) => void) | null;
  onerror: ((ev: Event & { error?: string }) => void) | null;
  onend: (() => void) | null;
}

function getRecognitionCtor(): (new () => SpeechRecognitionLike) | null {
  const w = window as unknown as Record<string, unknown>;
  return (w.SpeechRecognition || w.webkitSpeechRecognition) as (new () => SpeechRecognitionLike) | null;
}

export interface VoiceInputState {
  supported:    boolean;
  listening:    boolean;
  transcript:   string;
  interim:      string;
  error:        string | null;
}

/// Real, honest browser-capability detection - `supported: false` on
/// Firefox/Safari (no Web Speech API) rather than pretending it works
/// everywhere, so callers can hide the mic button rather than offer a
/// button that silently does nothing.
export function useVoiceInput(onFinalTranscript?: (text: string) => void) {
  const [state, setState] = useState<VoiceInputState>({
    supported: getRecognitionCtor() !== null,
    listening: false,
    transcript: '',
    interim: '',
    error: null,
  });
  const recognitionRef = useRef<SpeechRecognitionLike | null>(null);

  const start = useCallback(() => {
    const Ctor = getRecognitionCtor();
    if (!Ctor) {
      setState(s => ({ ...s, error: 'Speech recognition is not supported in this browser.' }));
      return;
    }
    const recognition = new Ctor();
    recognition.continuous = false;
    recognition.interimResults = true;
    recognition.lang = navigator.language || 'en-US';

    recognition.onresult = (ev: SpeechRecognitionEventLike) => {
      let finalText = '';
      let interimText = '';
      for (let i = ev.resultIndex; i < ev.results.length; i++) {
        const result = ev.results[i];
        if (result.isFinal) finalText += result[0].transcript;
        else interimText += result[0].transcript;
      }
      if (finalText) {
        setState(s => ({ ...s, transcript: finalText, interim: '' }));
        onFinalTranscript?.(finalText.trim());
      } else {
        setState(s => ({ ...s, interim: interimText }));
      }
    };

    recognition.onerror = (ev) => {
      setState(s => ({ ...s, listening: false, error: ev.error || 'Speech recognition error.' }));
    };

    recognition.onend = () => {
      setState(s => ({ ...s, listening: false }));
    };

    recognitionRef.current = recognition;
    setState(s => ({ ...s, listening: true, error: null, interim: '' }));
    recognition.start();
  }, [onFinalTranscript]);

  const stop = useCallback(() => {
    recognitionRef.current?.stop();
  }, []);

  useEffect(() => () => { recognitionRef.current?.stop(); }, []);

  return { ...state, start, stop };
}
