// A-45 Receipts log: what was sent to customers over SMS/WhatsApp and whether it was queued or failed.
// The engine keeps the log per source (GET /business/receipts?source_id=...), with no workspace-wide listing, so the
// log is opened per invoice (the invoice's own sends plus each of its payment receipts) or per POS sale id.
import React, { useCallback, useEffect, useState } from 'react';
import { getInvoice, listInvoiceDeliveries, listInvoices, listReceipts } from '../api';
import { formatKES } from '../lib/money';
import { Card, Empty, ErrorNotice, Field, Loading, inputClass, primaryButton, secondaryButton } from '../components/ui';
import { DeliveriesTable } from './InvoiceDetail';

const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export default function ReceiptsPage({ navigate }) {
  const [invoices, setInvoices] = useState([]);
  const [invoicesLoading, setInvoicesLoading] = useState(true);
  const [invoicesError, setInvoicesError] = useState(null);

  const [invoiceId, setInvoiceId] = useState('');
  const [saleId, setSaleId] = useState('');
  const [source, setSource] = useState(null); // { kind: 'invoice' | 'pos_sale', id, label }
  const [deliveries, setDeliveries] = useState([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);

  const loadInvoices = useCallback(() => {
    setInvoicesLoading(true);
    setInvoicesError(null);
    listInvoices({ limit: 500 })
      .then((rows) => setInvoices((Array.isArray(rows) ? rows : []).filter((r) => r.status !== 'draft')))
      .catch(setInvoicesError)
      .finally(() => setInvoicesLoading(false));
  }, []);
  useEffect(loadInvoices, [loadInvoices]);

  const showInvoice = async (id) => {
    setInvoiceId(id);
    if (!id) { setSource(null); setDeliveries([]); return; }
    setLoading(true);
    setError(null);
    try {
      const inv = await getInvoice(id);
      setSource({ kind: 'invoice', id, label: `${inv.invoice_number || 'Invoice'} · ${inv.customer_name}` });
      setDeliveries(await listInvoiceDeliveries(inv));
    } catch (err) {
      setError(err);
      setDeliveries([]);
    } finally {
      setLoading(false);
    }
  };

  const showSale = async (e) => {
    e.preventDefault();
    const id = saleId.trim();
    if (!UUID_RE.test(id)) { setError({ message: 'A POS sale id looks like 1b4e28ba-2fa1-11d2-883f-0016d3cca427.' }); return; }
    setInvoiceId('');
    setLoading(true);
    setError(null);
    try {
      const rows = await listReceipts(id);
      setSource({ kind: 'pos_sale', id, label: `POS sale ${id.slice(0, 8)}` });
      setDeliveries((rows || []).map((r) => ({ ...r, source_label: 'POS sale' })));
    } catch (err) {
      setError(err);
      setDeliveries([]);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-6 animate-fade-in">
      <Card title="Receipts log">
        <p className="text-xs text-textMuted">
          Every receipt or invoice sent by SMS or WhatsApp is logged with its delivery status. Pick an invoice, or enter a
          POS sale id, to see what was sent for it. To send a new receipt, open the invoice.
        </p>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <Field label="Invoice" htmlFor="receipts-invoice">
            {invoicesLoading ? <Loading label="Loading invoices…" /> : invoicesError ? (
              <ErrorNotice error={invoicesError} onRetry={loadInvoices} />
            ) : (
              <select id="receipts-invoice" className={inputClass} value={invoiceId} onChange={(e) => showInvoice(e.target.value)}>
                <option value="">Choose an issued invoice…</option>
                {invoices.map((inv) => (
                  <option key={inv.invoice_id} value={inv.invoice_id}>
                    {inv.invoice_number} · {inv.customer_name} · {formatKES(inv.total_amount)}
                  </option>
                ))}
              </select>
            )}
          </Field>
          <form onSubmit={showSale} className="flex items-end gap-2">
            <div className="flex-grow">
              <Field label="Or POS sale id" htmlFor="receipts-sale">
                <input id="receipts-sale" className={`${inputClass} font-mono`} value={saleId} onChange={(e) => setSaleId(e.target.value)} />
              </Field>
            </div>
            <button type="submit" className={secondaryButton}>Show</button>
          </form>
        </div>
      </Card>

      {(source || loading || error) && (
        <Card
          title={source ? `Sent for ${source.label}` : 'Receipts'}
          actions={source?.kind === 'invoice' && (
            <button type="button" className={primaryButton} onClick={() => navigate(`/invoices/${source.id}`)}>Open invoice</button>
          )}
        >
          {loading && <Loading />}
          {!loading && error && <ErrorNotice error={error} />}
          {!loading && !error && source && <DeliveriesTable deliveries={deliveries} />}
        </Card>
      )}

      {!source && !loading && !error && !invoicesLoading && !invoicesError && invoices.length === 0 && (
        <Empty>No issued invoices yet, so nothing has been sent.</Empty>
      )}
    </div>
  );
}
