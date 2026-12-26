import React, { useRef, useState } from 'react';
import { IconSend2, IconPaperclip, IconPlayerStopFilled, IconLoader2 } from '@tabler/icons-react';
import { uploadDocument } from '../api';
import { useToast } from './Toast';
import { errorMessage } from '../lib/errors';

export default function ChatComposer({ onSend, onStop, awaiting, disabled }: {
  onSend: (text: string) => void;
  onStop: () => void;
  awaiting: boolean;
  disabled?: boolean;
}) {
  const [value, setValue] = useState('');
  const [uploading, setUploading] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);
  const toast = useToast();

  const submit = (e: React.SyntheticEvent) => {
    e.preventDefault();
    const trimmed = value.trim();
    if (!trimmed || awaiting) return;
    onSend(trimmed);
    setValue('');
  };

  const handleFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    setUploading(true);
    try {
      const result = await uploadDocument(file, 'personal');
      if (result.auto_booked) {
        toast.success(
          `Scanned: ${result.extracted?.vendor || 'receipt'} — KES ${Number(result.extracted?.total_amount || 0).toLocaleString()} (${Math.round(result.confidence || 0)}% confidence)`
        );
      } else {
        toast.info('Receipt scanned but needs a quick review — confidence was too low to auto-book.');
      }
    } catch (err) {
      toast.error(errorMessage(err, 'Could not read that document.'));
    } finally {
      setUploading(false);
      if (fileRef.current) fileRef.current.value = '';
    }
  };

  return (
    <form
      onSubmit={submit}
      className="p-2 pl-3 bg-white rounded-[26px] border border-borderMuted shadow-elevated flex items-end gap-1.5"
    >
      <input
        ref={fileRef}
        type="file"
        accept=".pdf,.png,.jpg,.jpeg"
        className="sr-only"
        onChange={handleFile}
        aria-label="Upload a receipt or document"
      />
      <button
        type="button"
        onClick={() => fileRef.current?.click()}
        disabled={uploading || disabled}
        aria-label="Attach a receipt"
        title="Scan a receipt"
        className="flex-none w-9 h-9 mb-0.5 rounded-full flex items-center justify-center text-textMuted hover:bg-sidebar hover:text-text transition-colors disabled:opacity-50 disabled:pointer-events-none"
      >
        {uploading ? <IconLoader2 size={18} className="animate-spin" /> : <IconPaperclip size={18} stroke={1.8} />}
      </button>

      <textarea
        rows={1}
        value={value}
        disabled={disabled}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            submit(e);
          }
        }}
        placeholder="Ask Senti anything about your money…"
        className="flex-1 resize-none max-h-32 bg-transparent border-0 text-[14.5px] text-text placeholder:text-textFaint py-2 focus:outline-none disabled:opacity-60"
        style={{ scrollbarWidth: 'thin' }}
      />

      {awaiting ? (
        <button
          type="button"
          onClick={onStop}
          aria-label="Stop generating"
          title="Stop"
          className="flex-none w-9 h-9 rounded-full bg-text text-white flex items-center justify-center transition-colors active:scale-95"
        >
          <IconPlayerStopFilled size={14} />
        </button>
      ) : (
        <button
          type="submit"
          disabled={!value.trim() || disabled}
          aria-label="Send message"
          className="flex-none w-9 h-9 rounded-full bg-primary text-onPrimary hover:bg-[var(--color-primary-hover)] flex items-center justify-center transition-all active:scale-95 disabled:opacity-30 disabled:pointer-events-none"
        >
          <IconSend2 size={16} />
        </button>
      )}
    </form>
  );
}
