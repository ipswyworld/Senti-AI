import React, { useEffect, useRef, useState } from 'react';
import { IconCopy, IconCheck, IconPencil, IconRefresh, IconX } from '@tabler/icons-react';
import type { ChatMessage } from '../types';
import FeeResultCard, { parseFeeLines } from './FeeResultCard';
import RevealText from './RevealText';
import BlockRenderer from './blocks/BlockRenderer';

function TypingDots() {
  return (
    <div className="flex items-center gap-1.5 py-1" aria-label="Senti is thinking">
      {[0, 1, 2].map((i) => (
        <span
          key={i}
          className="w-1.5 h-1.5 rounded-full bg-textFaint"
          style={{
            animation: 'pulseSoft 1.1s ease-in-out infinite',
            animationDelay: `${i * 0.15}s`,
          }}
        />
      ))}
    </div>
  );
}

function CopyButton({ text, className = '' }: { text: string; className?: string }) {
  const [copied, setCopied] = useState(false);
  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch { /* clipboard permission denied - fail silently, button just won't confirm */ }
  };
  return (
    <button
      type="button"
      onClick={handleCopy}
      aria-label={copied ? 'Copied' : 'Copy message'}
      title={copied ? 'Copied' : 'Copy'}
      className={`p-1 rounded-md text-textFaint hover:text-text hover:bg-sidebar transition-colors ${className}`}
    >
      {copied ? <IconCheck size={13} /> : <IconCopy size={13} />}
    </button>
  );
}

// Restrained message treatment (ChatGPT/Claude, not a chat-bubble
// dashboard): the user's own turn gets a subtle neutral pill, right-
// aligned; Senti's replies are plain text at full column width, no
// bubble/border - the chrome that separates turns is spacing and
// alignment, not a colored box around every line.
export default function MessageBubble({ message, pending, isLatest, onEdit, onRegenerate, regenerating }: {
  message: ChatMessage;
  pending?: boolean;
  isLatest?: boolean;
  onEdit?: (messageId: string, content: string) => void;
  onRegenerate?: () => void;
  regenerating?: boolean;
}) {
  const isUser = message.role === 'user';
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(message.content);
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    if (editing && textareaRef.current) {
      textareaRef.current.focus();
      textareaRef.current.setSelectionRange(draft.length, draft.length);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [editing]);

  if (pending) {
    return (
      <div className="flex justify-start animate-slide-up">
        <TypingDots />
      </div>
    );
  }

  const feeResult = !isUser ? parseFeeLines(message.content) : null;

  if (feeResult) {
    return (
      <div className="flex justify-start animate-slide-up group">
        <div>
          <FeeResultCard text={message.content} />
          <div className="flex items-center gap-1 mt-1.5 opacity-0 group-hover:opacity-100 transition-opacity">
            <CopyButton text={message.content} />
            {isLatest && onRegenerate && (
              <button
                type="button"
                onClick={onRegenerate}
                disabled={regenerating}
                aria-label="Regenerate response"
                title="Regenerate"
                className="p-1 rounded-md text-textFaint hover:text-text hover:bg-sidebar transition-colors disabled:opacity-50"
              >
                <IconRefresh size={13} className={regenerating ? 'animate-spin' : ''} />
              </button>
            )}
          </div>
        </div>
      </div>
    );
  }

  if (isUser) {
    if (editing) {
      return (
        <div className="flex justify-end animate-slide-up">
          <div className="max-w-[85%] w-full rounded-2xl px-4 py-2.5 bg-sidebar">
            <textarea
              ref={textareaRef}
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              rows={Math.min(6, Math.max(1, draft.split('\n').length))}
              className="w-full bg-transparent text-[14.5px] text-text leading-relaxed outline-none resize-none"
            />
            <div className="flex items-center justify-end gap-2 mt-2">
              <button
                type="button"
                onClick={() => { setDraft(message.content); setEditing(false); }}
                className="btn-ghost !py-1 !px-2.5 text-[12.5px]"
              >
                <IconX size={13} /> Cancel
              </button>
              <button
                type="button"
                onClick={() => { setEditing(false); onEdit?.(message.message_id, draft.trim()); }}
                disabled={!draft.trim()}
                className="btn-primary !py-1 !px-3 text-[12.5px] disabled:opacity-50"
              >
                Save & resubmit
              </button>
            </div>
          </div>
        </div>
      );
    }

    return (
      <div className="flex justify-end animate-slide-up group">
        <div className="flex flex-col items-end">
          <div className="max-w-[75%] rounded-2xl px-4 py-2.5 bg-sidebar text-text">
            <p className="text-[14.5px] whitespace-pre-wrap leading-relaxed">{message.content}</p>
          </div>
          <div className="flex items-center gap-1 mt-1 opacity-0 group-hover:opacity-100 transition-opacity">
            <CopyButton text={message.content} />
            {onEdit && (
              <button
                type="button"
                onClick={() => setEditing(true)}
                aria-label="Edit message"
                title="Edit"
                className="p-1 rounded-md text-textFaint hover:text-text hover:bg-sidebar transition-colors"
              >
                <IconPencil size={13} />
              </button>
            )}
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="flex justify-start animate-slide-up group">
      <div className="max-w-full">
        {message.response_type && (
          <div className="flex items-center gap-1.5 mb-1.5 text-[10px] font-mono text-textFaint select-none">
            <span className="bg-sidebar text-primary-dark px-1.5 py-0.5 rounded font-medium">
              {message.response_type}
            </span>
            {typeof message.latency_ms === 'number' && <span>{message.latency_ms}ms</span>}
          </div>
        )}
        <RevealText
          text={message.content}
          active={Boolean(isLatest)}
          className="text-[14.5px] whitespace-pre-wrap leading-relaxed text-text"
        />
        <BlockRenderer blocks={message.blocks} />
        <div className="flex items-center gap-1 mt-1.5 opacity-0 group-hover:opacity-100 transition-opacity">
          <CopyButton text={message.content} />
          {isLatest && onRegenerate && (
            <button
              type="button"
              onClick={onRegenerate}
              disabled={regenerating}
              aria-label="Regenerate response"
              title="Regenerate"
              className="p-1 rounded-md text-textFaint hover:text-text hover:bg-sidebar transition-colors disabled:opacity-50"
            >
              <IconRefresh size={13} className={regenerating ? 'animate-spin' : ''} />
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
