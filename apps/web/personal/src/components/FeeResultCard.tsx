import React from 'react';
import { IconShieldCheck } from '@tabler/icons-react';

// Real FEE-formula output detector. The fee engine's compute/explain
// responses come back as newline-separated "Label: KES amount" lines
// (see the PAYE/EMI/TOT formulas under fee/) - this renders those as a
// structured card instead of raw text, generalizing the old prototype's
// hardcoded PAYE-only string match to any FEE-shaped response.
const LINE_PATTERN = /^([^:]{2,40}):\s*(KES\s*[\d,]+(?:\.\d{1,2})?)\s*$/i;

export function parseFeeLines(text: string) {
  const lines = text.split('\n').map((l) => l.trim()).filter(Boolean);
  const rows: { label: string; value: string }[] = [];
  let heading: string | null = null;
  for (const line of lines) {
    const match = line.match(LINE_PATTERN);
    if (match) {
      rows.push({ label: match[1].trim(), value: match[2].trim() });
    } else if (!heading && rows.length === 0) {
      heading = line;
    }
  }
  return rows.length >= 2 ? { heading, rows } : null;
}

export default function FeeResultCard({ text, bare = false }: { text: string; bare?: boolean }) {
  const parsed = parseFeeLines(text);
  if (!parsed) {
    return <p className="whitespace-pre-wrap text-sm leading-relaxed">{text}</p>;
  }

  const totalIdx = parsed.rows.findIndex((r) => /take.home|total|net/i.test(r.label));

  return (
    <div className={bare ? 'max-w-sm' : 'card-bezel p-4 max-w-sm'}>
      <div className="flex items-center justify-between mb-3">
        <span className="text-[11px] font-bold uppercase tracking-wide text-textMuted">
          {parsed.heading || 'Calculation result'}
        </span>
        <span className="badge-teal gap-1">
          <IconShieldCheck size={11} stroke={2.5} /> FEE
        </span>
      </div>
      <dl className="space-y-1.5">
        {parsed.rows.map((row, i) => (
          <div
            key={`${row.label}-${i}`}
            className={`flex items-baseline justify-between gap-3 text-sm ${
              i === totalIdx ? 'pt-2 mt-1 border-t border-borderMuted font-semibold text-text' : 'text-textMuted'
            }`}
          >
            <dt className="truncate">{row.label}</dt>
            <dd className={`font-mono flex-none ${i === totalIdx ? 'text-primary-700' : 'text-text'}`}>{row.value}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}
