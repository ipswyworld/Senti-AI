// A-45 New invoice: draft a sales invoice. Totals update live using lib/money.computeTotals, which follows
// invoice_engine.compute_line exactly (16% VAT on the discounted net, rounded half-up to cents), so what the screen
// shows is what the server stores. Saving creates a draft (POST /business/invoices, cashier role); issuing it (which
// gives it its number and posts it to the ledger) happens on the invoice's own page.
import React, { useMemo, useState } from 'react';
import { createInvoice } from '../api';
import { MAX_LINES, VAT_CODES, centsToString, computeTotals, formatKES } from '../lib/money';
import { Card, ErrorNotice, Field, inputClass, primaryButton, secondaryButton, dangerButton } from '../components/ui';

let nextKey = 1;
const blankLine = () => ({ key: nextKey++, description: '', quantity: '1', unit_price: '', discount: '', vat_code: 'standard' });

const blankToNull = (v) => {
  const t = String(v ?? '').trim();
  return t === '' ? null : t;
};

export default function NewInvoicePage({ navigate }) {
  const [customer, setCustomer] = useState({ name: '', pin: '', phone: '', email: '' });
  const [dueDate, setDueDate] = useState('');
  const [etrSerial, setEtrSerial] = useState('');
  const [notes, setNotes] = useState('');
  const [lines, setLines] = useState(() => [blankLine()]);
  const [touched, setTouched] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState(null);

  const totals = useMemo(() => computeTotals(lines), [lines]);
  const lineErrors = useMemo(() => {
    const byIndex = {};
    totals.errors.forEach((e) => { if (e.index !== null) byIndex[e.index] = e.message; });
    return byIndex;
  }, [totals]);
  const invoiceErrors = totals.errors.filter((e) => e.index === null).map((e) => e.message);
  const customerMissing = !customer.name.trim();
  const canSave = !customerMissing && totals.errors.length === 0 && !saving;

  const updateLine = (key, patch) => setLines((prev) => prev.map((l) => (l.key === key ? { ...l, ...patch } : l)));
  const removeLine = (key) => setLines((prev) => prev.filter((l) => l.key !== key));
  const addLine = () => setLines((prev) => (prev.length >= MAX_LINES ? prev : [...prev, blankLine()]));

  const onSubmit = async (e) => {
    e.preventDefault();
    setTouched(true);
    if (!canSave) return;
    setSaving(true);
    setError(null);
    try {
      const created = await createInvoice({
        customer_name: customer.name.trim(),
        customer_pin: blankToNull(customer.pin)?.toUpperCase() ?? null,
        customer_phone: blankToNull(customer.phone),
        customer_email: blankToNull(customer.email),
        due_date: blankToNull(dueDate),
        etr_serial: blankToNull(etrSerial),
        notes: blankToNull(notes),
        currency: 'KES',
        lines: lines.map((l) => ({
          description: l.description.trim(),
          quantity: String(l.quantity).trim() || '1',
          unit_price: String(l.unit_price).trim() || '0',
          discount: String(l.discount).trim() || '0',
          vat_code: l.vat_code,
        })),
      });
      navigate(created?.invoice_id ? `/invoices/${created.invoice_id}` : '/invoices');
    } catch (err) {
      setError(err);
      setSaving(false);
    }
  };

  return (
    <form onSubmit={onSubmit} className="space-y-6 animate-fade-in" noValidate>
      <Card
        title="New invoice"
        actions={<button type="button" className={secondaryButton} onClick={() => navigate('/invoices')}>Back to invoices</button>}
      >
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          <Field label="Customer name *" htmlFor="inv-customer-name">
            <input id="inv-customer-name" className={inputClass} value={customer.name} required
              aria-invalid={touched && customerMissing}
              onChange={(e) => setCustomer({ ...customer, name: e.target.value })} />
          </Field>
          <Field label="Customer KRA PIN" htmlFor="inv-customer-pin" hint="Fill in for VAT-registered buyers; it decides which KRA register the sale goes in.">
            <input id="inv-customer-pin" className={inputClass} value={customer.pin} placeholder="P051234567Z"
              onChange={(e) => setCustomer({ ...customer, pin: e.target.value })} />
          </Field>
          <Field label="Customer phone" htmlFor="inv-customer-phone" hint="Used to send the invoice or receipt by SMS/WhatsApp.">
            <input id="inv-customer-phone" className={inputClass} value={customer.phone} placeholder="0712 345 678" inputMode="tel"
              onChange={(e) => setCustomer({ ...customer, phone: e.target.value })} />
          </Field>
          <Field label="Customer email" htmlFor="inv-customer-email">
            <input id="inv-customer-email" type="email" className={inputClass} value={customer.email}
              onChange={(e) => setCustomer({ ...customer, email: e.target.value })} />
          </Field>
          <Field label="Due date" htmlFor="inv-due-date" hint="Leave blank for 30 days after the invoice is issued.">
            <input id="inv-due-date" type="date" className={inputClass} value={dueDate} onChange={(e) => setDueDate(e.target.value)} />
          </Field>
          <Field label="ETR / eTIMS serial" htmlFor="inv-etr">
            <input id="inv-etr" className={inputClass} value={etrSerial} onChange={(e) => setEtrSerial(e.target.value)} />
          </Field>
        </div>
        {touched && customerMissing && <p className="text-[11px] text-red-600">Customer name is required.</p>}
      </Card>

      <Card title="Line items" actions={<button type="button" className={secondaryButton} onClick={addLine} disabled={lines.length >= MAX_LINES}>Add line</button>}>
        <div className="overflow-x-auto">
          <table className="w-full text-xs">
            <caption className="sr-only">Invoice line items</caption>
            <thead>
              <tr className="text-left text-textMuted border-b border-indigo-100">
                <th scope="col" className="py-2 pr-2 font-semibold min-w-[180px]">Description</th>
                <th scope="col" className="py-2 pr-2 font-semibold w-20">Qty</th>
                <th scope="col" className="py-2 pr-2 font-semibold w-28">Unit price (KES, excl. VAT)</th>
                <th scope="col" className="py-2 pr-2 font-semibold w-24">Discount (KES)</th>
                <th scope="col" className="py-2 pr-2 font-semibold w-36">VAT</th>
                <th scope="col" className="py-2 pr-2 font-semibold text-right">Net</th>
                <th scope="col" className="py-2 pr-2 font-semibold text-right">VAT</th>
                <th scope="col" className="py-2 pr-2 font-semibold text-right">Line total</th>
                <th scope="col" className="py-2"><span className="sr-only">Remove</span></th>
              </tr>
            </thead>
            <tbody>
              {lines.map((l, i) => {
                const c = totals.lines[i];
                const err = lineErrors[i];
                const n = i + 1;
                return (
                  <React.Fragment key={l.key}>
                    <tr className="align-top">
                      <td className="py-1.5 pr-2">
                        <input aria-label={`Line ${n} description`} className={inputClass} value={l.description}
                          onChange={(e) => updateLine(l.key, { description: e.target.value })} />
                      </td>
                      <td className="py-1.5 pr-2">
                        <input aria-label={`Line ${n} quantity`} className={`${inputClass} font-mono`} inputMode="decimal" value={l.quantity}
                          onChange={(e) => updateLine(l.key, { quantity: e.target.value })} />
                      </td>
                      <td className="py-1.5 pr-2">
                        <input aria-label={`Line ${n} unit price`} className={`${inputClass} font-mono`} inputMode="decimal" value={l.unit_price} placeholder="0.00"
                          onChange={(e) => updateLine(l.key, { unit_price: e.target.value })} />
                      </td>
                      <td className="py-1.5 pr-2">
                        <input aria-label={`Line ${n} discount`} className={`${inputClass} font-mono`} inputMode="decimal" value={l.discount} placeholder="0.00"
                          onChange={(e) => updateLine(l.key, { discount: e.target.value })} />
                      </td>
                      <td className="py-1.5 pr-2">
                        <select aria-label={`Line ${n} VAT code`} className={inputClass} value={l.vat_code}
                          onChange={(e) => updateLine(l.key, { vat_code: e.target.value })}>
                          {VAT_CODES.map((v) => <option key={v.value} value={v.value}>{v.label}</option>)}
                        </select>
                      </td>
                      <td className="py-1.5 pr-2 text-right font-mono pt-3.5">{c && !c.error ? centsToString(c.netCents) : '—'}</td>
                      <td className="py-1.5 pr-2 text-right font-mono pt-3.5">{c && !c.error ? centsToString(c.vatCents) : '—'}</td>
                      <td className="py-1.5 pr-2 text-right font-mono font-semibold pt-3.5" data-testid={`line-total-${n}`}>
                        {c && !c.error ? centsToString(c.totalCents) : '—'}
                      </td>
                      <td className="py-1.5">
                        <button type="button" className={`${dangerButton} px-2 py-1`} onClick={() => removeLine(l.key)}
                          disabled={lines.length === 1} aria-label={`Remove line ${n}`}>
                          ×
                        </button>
                      </td>
                    </tr>
                    {err && (touched || l.description || l.unit_price) && (
                      <tr><td colSpan={9} className="pb-2 text-[11px] text-red-600">Line {n}: {err}</td></tr>
                    )}
                  </React.Fragment>
                );
              })}
            </tbody>
          </table>
        </div>

        <div className="flex flex-col md:flex-row md:justify-between gap-4">
          <div className="md:w-1/2">
            <Field label="Notes" htmlFor="inv-notes">
              <textarea id="inv-notes" rows={3} className={inputClass} value={notes} onChange={(e) => setNotes(e.target.value)} />
            </Field>
          </div>
          <dl className="md:w-72 text-xs space-y-1.5 bg-indigo-50/20 p-3 rounded-xl border border-indigo-100/50" aria-label="Invoice totals">
            <div className="flex justify-between"><dt className="text-textMuted">Subtotal (net)</dt><dd className="font-mono" data-testid="subtotal">{formatKES(totals.subtotalCents)}</dd></div>
            <div className="flex justify-between"><dt className="text-textMuted">VAT</dt><dd className="font-mono" data-testid="vat-total">{formatKES(totals.vatCents)}</dd></div>
            <div className="flex justify-between font-bold text-primary border-t border-indigo-100 pt-1.5"><dt>Total</dt><dd className="font-mono" data-testid="grand-total">{formatKES(totals.totalCents)}</dd></div>
          </dl>
        </div>
        {touched && invoiceErrors.map((m) => <p key={m} className="text-[11px] text-red-600">{m}</p>)}
      </Card>

      <ErrorNotice error={error} />
      <div className="flex justify-end gap-2">
        <button type="button" className={secondaryButton} onClick={() => navigate('/invoices')}>Cancel</button>
        <button type="submit" className={primaryButton} disabled={saving}>{saving ? 'Saving…' : 'Save draft'}</button>
      </div>
    </form>
  );
}
