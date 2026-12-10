// A-45 Invoice detail: lines, totals and payments of one invoice, with the actions its status allows:
//   draft                     -> issue (cashier), void (manager)
//   issued / partially_paid   -> record payment (cashier), send by SMS/WhatsApp (cashier), void if nothing paid (manager)
//   paid                      -> send receipt
//   void                      -> read only
// The engine enforces all of this too; its 400/403 messages are shown as they come.
import React, { useCallback, useEffect, useState } from 'react';
import { getInvoice, issueInvoice, listInvoiceDeliveries, recordInvoicePayment, sendReceipt, voidInvoice } from '../api';
import { centsToDecimalString, formatKES, toCents } from '../lib/money';
import {
  Card, Empty, ErrorNotice, Field, Loading, StatusBadge, SuccessNotice, formatDate,
  dangerButton, inputClass, primaryButton, secondaryButton,
} from '../components/ui';

export const PAYMENT_METHODS = [
  { value: 'mpesa', label: 'M-Pesa' },
  { value: 'cash', label: 'Cash' },
  { value: 'bank', label: 'Bank transfer' },
  { value: 'card', label: 'Card' },
];
const METHOD_LABEL = Object.fromEntries(PAYMENT_METHODS.map((m) => [m.value, m.label]));
const VAT_LABEL = { standard: '16%', zero_rated: 'Zero-rated', exempt: 'Exempt' };
// "2.000" -> "2", "1.500" -> "1.5", "10" stays "10".
const formatQty = (q) => {
  const s = String(q ?? '');
  return s.includes('.') ? s.replace(/0+$/, '').replace(/\.$/, '') : s;
};

function IssuePanel({ invoice, onDone }) {
  const [date, setDate] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  const submit = async (e) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      onDone(await issueInvoice(invoice.invoice_id, date || undefined), 'Invoice issued and posted to the ledger.');
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };
  return (
    <Card title="Issue invoice">
      <p className="text-xs text-textMuted">
        Issuing gives the invoice its number (INV-year-sequence) and posts it to the ledger. It can no longer be edited afterwards.
      </p>
      <form onSubmit={submit} className="flex flex-wrap items-end gap-3">
        <Field label="Invoice date" htmlFor="issue-date" hint="Blank means today.">
          <input id="issue-date" type="date" className={inputClass} value={date} onChange={(e) => setDate(e.target.value)} />
        </Field>
        <button type="submit" className={primaryButton} disabled={busy}>{busy ? 'Issuing…' : 'Issue invoice'}</button>
      </form>
      <ErrorNotice error={error} />
    </Card>
  );
}

function PaymentPanel({ invoice, onDone }) {
  const balanceCents = toCents(invoice.balance_due) ?? 0n;
  const [amount, setAmount] = useState(() => centsToDecimalString(balanceCents));
  const [method, setMethod] = useState('mpesa');
  const [reference, setReference] = useState('');
  const [paidOn, setPaidOn] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  const [localError, setLocalError] = useState('');

  const submit = async (e) => {
    e.preventDefault();
    const cents = toCents(amount, { allowNegative: false });
    if (cents === null || cents <= 0n) { setLocalError('Enter an amount more than zero.'); return; }
    if (cents > balanceCents) { setLocalError(`The amount is more than the balance due (${formatKES(balanceCents)}).`); return; }
    setLocalError('');
    setBusy(true);
    setError(null);
    try {
      const res = await recordInvoicePayment(invoice.invoice_id, {
        amount: centsToDecimalString(cents), method, reference: reference.trim(), paidOn: paidOn || undefined,
      });
      onDone(res?.invoice, `Payment of ${formatKES(cents)} recorded.`);
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card title="Record payment">
      <form onSubmit={submit} className="grid grid-cols-1 md:grid-cols-5 gap-3 items-end" noValidate>
        <Field label="Amount (KES)" htmlFor="pay-amount">
          <input id="pay-amount" className={`${inputClass} font-mono`} inputMode="decimal" value={amount} onChange={(e) => setAmount(e.target.value)} />
        </Field>
        <Field label="Method" htmlFor="pay-method">
          <select id="pay-method" className={inputClass} value={method} onChange={(e) => setMethod(e.target.value)}>
            {PAYMENT_METHODS.map((m) => <option key={m.value} value={m.value}>{m.label}</option>)}
          </select>
        </Field>
        <Field label={method === 'mpesa' ? 'M-Pesa code' : 'Reference'} htmlFor="pay-ref">
          <input id="pay-ref" className={inputClass} value={reference} onChange={(e) => setReference(e.target.value)}
            placeholder={method === 'mpesa' ? 'QJK1AB2CD3' : 'Optional'} />
        </Field>
        <Field label="Paid on" htmlFor="pay-date" hint="Blank means today.">
          <input id="pay-date" type="date" className={inputClass} value={paidOn} onChange={(e) => setPaidOn(e.target.value)} />
        </Field>
        <button type="submit" className={primaryButton} disabled={busy}>{busy ? 'Recording…' : 'Record payment'}</button>
      </form>
      {localError && <p className="text-[11px] text-red-600" role="alert">{localError}</p>}
      <ErrorNotice error={error} />
    </Card>
  );
}

function SendPanel({ invoice, onSent }) {
  const payments = invoice.payments || [];
  const [what, setWhat] = useState(payments.length ? `payment:${payments[payments.length - 1].payment_id}` : 'invoice');
  const [channel, setChannel] = useState('whatsapp');
  const [phone, setPhone] = useState(invoice.customer_phone || '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  const [result, setResult] = useState(null);

  const submit = async (e) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    setResult(null);
    const [kind, id] = what.split(':');
    try {
      const res = await sendReceipt({
        sourceType: kind === 'payment' ? 'invoice_payment' : 'invoice',
        sourceId: kind === 'payment' ? id : invoice.invoice_id,
        channel,
        phone: phone.trim(),
      });
      setResult(res);
      onSent();
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card title="Send to customer">
      <form onSubmit={submit} className="grid grid-cols-1 md:grid-cols-4 gap-3 items-end">
        <Field label="What to send" htmlFor="send-what">
          <select id="send-what" className={inputClass} value={what} onChange={(e) => setWhat(e.target.value)}>
            {invoice.status !== 'paid' && <option value="invoice">Invoice (balance due)</option>}
            {invoice.status === 'paid' && <option value="invoice">Invoice summary</option>}
            {payments.map((p) => (
              <option key={p.payment_id} value={`payment:${p.payment_id}`}>
                Receipt for {formatKES(p.amount)} ({METHOD_LABEL[p.method] || p.method}, {formatDate(p.paid_on)})
              </option>
            ))}
          </select>
        </Field>
        <Field label="Channel" htmlFor="send-channel">
          <select id="send-channel" className={inputClass} value={channel} onChange={(e) => setChannel(e.target.value)}>
            <option value="whatsapp">WhatsApp</option>
            <option value="sms">SMS</option>
          </select>
        </Field>
        <Field label="Phone" htmlFor="send-phone" hint="Kenyan mobile, e.g. 0712 345 678">
          <input id="send-phone" className={inputClass} inputMode="tel" required value={phone} onChange={(e) => setPhone(e.target.value)} />
        </Field>
        <button type="submit" className={primaryButton} disabled={busy || !phone.trim()}>{busy ? 'Sending…' : 'Send'}</button>
      </form>
      <ErrorNotice error={error} />
      {result && result.status === 'failed' && (
        <ErrorNotice error={{ message: `Could not hand the message to the delivery service${result.error ? `: ${result.error}` : ''}. It is logged as failed; try again later.` }} />
      )}
      {result && result.status !== 'failed' && (
        <SuccessNotice>
          Queued for {result.channel === 'sms' ? 'SMS' : 'WhatsApp'} to {result.phone}.
          {result.body && <pre className="mt-2 whitespace-pre-wrap font-sans text-[11px] text-emerald-900">{result.body}</pre>}
        </SuccessNotice>
      )}
    </Card>
  );
}

function VoidPanel({ invoice, onDone }) {
  const [open, setOpen] = useState(false);
  const [reason, setReason] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  const submit = async (e) => {
    e.preventDefault();
    if (!reason.trim()) return;
    setBusy(true);
    setError(null);
    try {
      onDone(await voidInvoice(invoice.invoice_id, reason.trim()), 'Invoice voided.');
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };
  return (
    <Card title="Void invoice">
      {!open ? (
        <div className="flex items-center justify-between gap-3 flex-wrap">
          <p className="text-xs text-textMuted">
            Voiding reverses the ledger entry. Only possible while nothing has been paid; needs the Manager role.
          </p>
          <button type="button" className={dangerButton} onClick={() => setOpen(true)}>Void invoice</button>
        </div>
      ) : (
        <form onSubmit={submit} className="flex flex-wrap items-end gap-3">
          <div className="flex-grow min-w-[240px]">
            <Field label="Reason (required)" htmlFor="void-reason">
              <input id="void-reason" className={inputClass} value={reason} onChange={(e) => setReason(e.target.value)} required />
            </Field>
          </div>
          <button type="submit" className={dangerButton} disabled={busy || !reason.trim()}>{busy ? 'Voiding…' : 'Confirm void'}</button>
          <button type="button" className={secondaryButton} onClick={() => setOpen(false)}>Cancel</button>
        </form>
      )}
      <ErrorNotice error={error} />
    </Card>
  );
}

export function DeliveriesTable({ deliveries }) {
  if (!deliveries.length) return <Empty>No receipts or invoices sent yet.</Empty>;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs">
        <caption className="sr-only">Messages sent to the customer</caption>
        <thead>
          <tr className="text-left text-textMuted border-b border-indigo-100">
            <th scope="col" className="py-2 pr-3 font-semibold">Sent</th>
            <th scope="col" className="py-2 pr-3 font-semibold">For</th>
            <th scope="col" className="py-2 pr-3 font-semibold">Channel</th>
            <th scope="col" className="py-2 pr-3 font-semibold">Phone</th>
            <th scope="col" className="py-2 pr-3 font-semibold">Status</th>
          </tr>
        </thead>
        <tbody>
          {deliveries.map((d) => (
            <tr key={d.delivery_id} className="border-b border-indigo-50 align-top">
              <td className="py-2 pr-3">{formatDate(d.created_at)}</td>
              <td className="py-2 pr-3">{d.source_label || d.source_type?.replace(/_/g, ' ')}</td>
              <td className="py-2 pr-3">{d.channel === 'sms' ? 'SMS' : 'WhatsApp'}</td>
              <td className="py-2 pr-3 font-mono">{d.phone}</td>
              <td className="py-2 pr-3">
                <StatusBadge status={d.status} />
                {d.error && <span className="block text-[10px] text-red-600 mt-0.5">{d.error}</span>}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export default function InvoiceDetailPage({ invoiceId, navigate }) {
  const [invoice, setInvoice] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);
  const [notice, setNotice] = useState('');
  const [deliveries, setDeliveries] = useState([]);
  const [deliveriesError, setDeliveriesError] = useState(null);

  const loadDeliveries = useCallback((inv) => {
    if (!inv || inv.status === 'draft') { setDeliveries([]); return; }
    setDeliveriesError(null);
    listInvoiceDeliveries(inv).then(setDeliveries).catch(setDeliveriesError);
  }, []);

  const load = useCallback(() => {
    setLoading(true);
    setError(null);
    getInvoice(invoiceId)
      .then((inv) => { setInvoice(inv); loadDeliveries(inv); })
      .catch(setError)
      .finally(() => setLoading(false));
  }, [invoiceId, loadDeliveries]);
  useEffect(load, [load]);

  const onActionDone = (updated, message) => {
    setNotice(message);
    if (updated) { setInvoice(updated); loadDeliveries(updated); } else load();
  };

  const back = <button type="button" className={secondaryButton} onClick={() => navigate('/invoices')}>Back to invoices</button>;

  if (loading) return <Card title="Invoice" actions={back}><Loading label="Loading invoice…" /></Card>;
  if (error) {
    return (
      <Card title="Invoice" actions={back}>
        <ErrorNotice error={error.status === 404 ? { message: 'This invoice was not found in your workspace.' } : error} onRetry={error.status === 404 ? undefined : load} />
      </Card>
    );
  }
  if (!invoice) return null;

  const { status } = invoice;
  const payable = status === 'issued' || status === 'partially_paid';
  const paidCents = toCents(invoice.paid_amount) ?? 0n;
  const canVoid = status !== 'void' && paidCents === 0n;

  return (
    <div className="space-y-6 animate-fade-in">
      <Card
        title={(
          <span className="flex items-center gap-2">
            <span className="font-mono">{invoice.invoice_number || 'Draft invoice'}</span>
            <StatusBadge status={status} />
          </span>
        )}
        actions={back}
      >
        <SuccessNotice>{notice}</SuccessNotice>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4 text-xs">
          <dl className="space-y-1">
            <dt className="text-[10px] uppercase font-semibold text-textMuted">Customer</dt>
            <dd className="font-semibold text-primary">{invoice.customer_name}</dd>
            {invoice.customer_pin && <dd>KRA PIN {invoice.customer_pin}</dd>}
            {invoice.customer_phone && <dd>{invoice.customer_phone}</dd>}
            {invoice.customer_email && <dd>{invoice.customer_email}</dd>}
          </dl>
          <dl className="space-y-1">
            <div className="flex gap-2"><dt className="text-textMuted w-24">Invoice date</dt><dd>{formatDate(invoice.invoice_date)}</dd></div>
            <div className="flex gap-2"><dt className="text-textMuted w-24">Due date</dt><dd>{formatDate(invoice.due_date)}</dd></div>
            {invoice.etr_serial && <div className="flex gap-2"><dt className="text-textMuted w-24">ETR serial</dt><dd>{invoice.etr_serial}</dd></div>}
          </dl>
          <dl className="space-y-1 md:text-right">
            <div className="flex justify-between md:justify-end gap-3"><dt className="text-textMuted">Total</dt><dd className="font-mono font-bold text-primary">{formatKES(invoice.total_amount)}</dd></div>
            <div className="flex justify-between md:justify-end gap-3"><dt className="text-textMuted">Paid</dt><dd className="font-mono">{formatKES(invoice.paid_amount)}</dd></div>
            <div className="flex justify-between md:justify-end gap-3"><dt className="text-textMuted">Balance due</dt><dd className="font-mono font-semibold">{status === 'void' ? '—' : formatKES(invoice.balance_due)}</dd></div>
          </dl>
        </div>
        {status === 'void' && (
          <p className="text-xs bg-red-50 border border-red-100 text-red-700 rounded-lg p-3">
            Voided {formatDate(invoice.voided_at)}{invoice.void_reason ? `: ${invoice.void_reason}` : ''}
          </p>
        )}

        <div className="overflow-x-auto">
          <table className="w-full text-xs">
            <caption className="sr-only">Invoice lines</caption>
            <thead>
              <tr className="text-left text-textMuted border-b border-indigo-100">
                <th scope="col" className="py-2 pr-3 font-semibold">#</th>
                <th scope="col" className="py-2 pr-3 font-semibold">Description</th>
                <th scope="col" className="py-2 pr-3 font-semibold text-right">Qty</th>
                <th scope="col" className="py-2 pr-3 font-semibold text-right">Unit price</th>
                <th scope="col" className="py-2 pr-3 font-semibold text-right">Discount</th>
                <th scope="col" className="py-2 pr-3 font-semibold">VAT</th>
                <th scope="col" className="py-2 pr-3 font-semibold text-right">Net</th>
                <th scope="col" className="py-2 pr-3 font-semibold text-right">VAT amount</th>
                <th scope="col" className="py-2 pr-3 font-semibold text-right">Line total</th>
              </tr>
            </thead>
            <tbody>
              {(invoice.lines || []).map((l) => (
                <tr key={l.line_id || l.line_no} className="border-b border-indigo-50">
                  <td className="py-2 pr-3">{l.line_no}</td>
                  <td className="py-2 pr-3">{l.description}</td>
                  <td className="py-2 pr-3 text-right font-mono">{formatQty(l.quantity)}</td>
                  <td className="py-2 pr-3 text-right font-mono">{formatKES(l.unit_price)}</td>
                  <td className="py-2 pr-3 text-right font-mono">{formatKES(l.discount)}</td>
                  <td className="py-2 pr-3">{VAT_LABEL[l.vat_code] || l.vat_code}</td>
                  <td className="py-2 pr-3 text-right font-mono">{formatKES(l.net_amount)}</td>
                  <td className="py-2 pr-3 text-right font-mono">{formatKES(l.vat_amount)}</td>
                  <td className="py-2 pr-3 text-right font-mono">{formatKES(l.line_total)}</td>
                </tr>
              ))}
            </tbody>
            <tfoot className="text-xs">
              <tr><td colSpan={8} className="pt-2 pr-3 text-right text-textMuted">Subtotal</td><td className="pt-2 pr-3 text-right font-mono">{formatKES(invoice.subtotal)}</td></tr>
              <tr><td colSpan={8} className="pr-3 text-right text-textMuted">VAT</td><td className="pr-3 text-right font-mono">{formatKES(invoice.vat_amount)}</td></tr>
              <tr><td colSpan={8} className="pr-3 text-right font-bold text-primary">Total</td><td className="pr-3 text-right font-mono font-bold text-primary">{formatKES(invoice.total_amount)}</td></tr>
            </tfoot>
          </table>
        </div>
        {invoice.notes && <p className="text-xs text-textMuted whitespace-pre-wrap">{invoice.notes}</p>}
      </Card>

      {status === 'draft' && <IssuePanel invoice={invoice} onDone={onActionDone} />}
      {payable && <PaymentPanel key={invoice.balance_due} invoice={invoice} onDone={onActionDone} />}

      <Card title="Payments">
        {(invoice.payments || []).length === 0 ? (
          <Empty>No payments recorded.</Empty>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <caption className="sr-only">Payments received</caption>
              <thead>
                <tr className="text-left text-textMuted border-b border-indigo-100">
                  <th scope="col" className="py-2 pr-3 font-semibold">Paid on</th>
                  <th scope="col" className="py-2 pr-3 font-semibold">Method</th>
                  <th scope="col" className="py-2 pr-3 font-semibold">Reference</th>
                  <th scope="col" className="py-2 pr-3 font-semibold text-right">Amount</th>
                </tr>
              </thead>
              <tbody>
                {invoice.payments.map((p) => (
                  <tr key={p.payment_id} className="border-b border-indigo-50">
                    <td className="py-2 pr-3">{formatDate(p.paid_on)}</td>
                    <td className="py-2 pr-3">{METHOD_LABEL[p.method] || p.method}</td>
                    <td className="py-2 pr-3 font-mono">{p.reference || '—'}</td>
                    <td className="py-2 pr-3 text-right font-mono">{formatKES(p.amount)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      {(payable || status === 'paid') && (
        <SendPanel key={(invoice.payments || []).length} invoice={invoice} onSent={() => loadDeliveries(invoice)} />
      )}

      {status !== 'draft' && (
        <Card title="Receipts sent">
          {deliveriesError ? <ErrorNotice error={deliveriesError} onRetry={() => loadDeliveries(invoice)} /> : <DeliveriesTable deliveries={deliveries} />}
        </Card>
      )}

      {canVoid && <VoidPanel invoice={invoice} onDone={onActionDone} />}
    </div>
  );
}
