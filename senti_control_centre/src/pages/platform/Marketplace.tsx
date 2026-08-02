// senti_control_centre/src/pages/platform/Marketplace.tsx
//
// Real gap closed: this page previously called `/api/v2/marketplace/items`
// (a URL that was never registered on the backend - always 404'd) and
// silently fell through to a hardcoded 4-item fake array on every load,
// with a "Activate" button that called a per-tenant-scoped endpoint with
// a literal tenant_id of 'all', which the real backend has no concept of.
// This is the real catalog console: list every listing (active and
// inactive), create/edit real rows, and toggle visibility - the actual
// "team can update the marketplace" capability, wired to real staff-only
// CRUD endpoints (core/api/src/marketplace/admin.rs).

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn, Modal, FormField, Input, Select } from '../../components/common/PageHeader';
import { useNotificationStore } from '../../stores/notificationStore';

interface MarketplaceItem {
  item_id: string;
  slug: string;
  section_id: string;
  category_id: string | null;
  item_type: string;
  name: string;
  tagline: string | null;
  description: string | null;
  icon_url: string | null;
  min_tier: string;
  is_free: boolean;
  pricing_model: string;
  price_monthly: number | null;
  price_annual: number | null;
  currency: string;
  developer: string;
  version: string;
  tags: string[];
  is_active: boolean;
  is_featured: boolean;
  install_count: number;
  created_at: string;
  updated_at: string;
}

const ITEM_TYPES = ['tool', 'skill', 'mcp', 'integration', 'template', 'pack', 'data_feed'];
const TIERS = ['personal', 'business', 'institutional'];

const emptyForm = {
  slug: '', section_id: '', category_id: '', item_type: 'tool', name: '', tagline: '',
  description: '', icon_url: '', min_tier: 'personal', is_free: true, pricing_model: 'included',
  price_monthly: '', price_annual: '', currency: 'KES', developer: 'Senti AI', tags: '',
};

export default function Marketplace() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<MarketplaceItem | null>(null);
  const [form, setForm] = useState(emptyForm);
  const [filter, setFilter] = useState<'all' | 'active' | 'inactive'>('all');

  const { data: items, isLoading, isError, error } = useQuery<MarketplaceItem[]>({
    queryKey: ['marketplace-items'],
    queryFn: () => adminApi.marketplaceItems(),
  });

  const createMut = useMutation({
    mutationFn: (body: any) => adminApi.createMarketplaceItem(body),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Listing created', message: 'The new marketplace item is live.' });
      qc.invalidateQueries({ queryKey: ['marketplace-items'] });
      closeModal();
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Create failed', message: e.message }),
  });

  const updateMut = useMutation({
    mutationFn: ({ id, body }: { id: string; body: any }) => adminApi.updateMarketplaceItem(id, body),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Listing updated', message: 'Changes saved.' });
      qc.invalidateQueries({ queryKey: ['marketplace-items'] });
      closeModal();
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Update failed', message: e.message }),
  });

  const visibilityMut = useMutation({
    mutationFn: ({ id, isActive }: { id: string; isActive: boolean }) =>
      adminApi.setMarketplaceItemVisibility(id, isActive),
    onSuccess: (_, vars) => {
      addNotif({
        type: 'success',
        title: vars.isActive ? 'Listing shown' : 'Listing hidden',
        message: vars.isActive ? 'Visible in the catalog again.' : 'Removed from the customer-facing catalog.',
      });
      qc.invalidateQueries({ queryKey: ['marketplace-items'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Update failed', message: e.message }),
  });

  const deleteMut = useMutation({
    mutationFn: (id: string) => adminApi.deleteMarketplaceItem(id),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Listing deleted', message: 'Removed permanently.' });
      qc.invalidateQueries({ queryKey: ['marketplace-items'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Delete failed', message: e.message }),
  });

  function closeModal() {
    setModalOpen(false);
    setEditing(null);
    setForm(emptyForm);
  }

  function openCreate() {
    setEditing(null);
    setForm(emptyForm);
    setModalOpen(true);
  }

  function openEdit(item: MarketplaceItem) {
    setEditing(item);
    setForm({
      slug: item.slug, section_id: item.section_id, category_id: item.category_id || '',
      item_type: item.item_type, name: item.name, tagline: item.tagline || '',
      description: item.description || '', icon_url: item.icon_url || '', min_tier: item.min_tier,
      is_free: item.is_free, pricing_model: item.pricing_model,
      price_monthly: item.price_monthly?.toString() || '', price_annual: item.price_annual?.toString() || '',
      currency: item.currency, developer: item.developer, tags: item.tags.join(', '),
    });
    setModalOpen(true);
  }

  function submit() {
    const tags = form.tags.split(',').map(t => t.trim()).filter(Boolean);
    const priceMonthly = form.price_monthly ? parseFloat(form.price_monthly) : null;
    const priceAnnual = form.price_annual ? parseFloat(form.price_annual) : null;

    if (editing) {
      updateMut.mutate({
        id: editing.item_id,
        body: {
          name: form.name, tagline: form.tagline || null, description: form.description || null,
          icon_url: form.icon_url || null, min_tier: form.min_tier, is_free: form.is_free,
          pricing_model: form.pricing_model, price_monthly: priceMonthly, price_annual: priceAnnual,
          tags,
        },
      });
    } else {
      createMut.mutate({
        slug: form.slug, section_id: form.section_id, category_id: form.category_id || null,
        item_type: form.item_type, name: form.name, tagline: form.tagline || null,
        description: form.description || null, icon_url: form.icon_url || null, min_tier: form.min_tier,
        is_free: form.is_free, pricing_model: form.pricing_model, price_monthly: priceMonthly,
        price_annual: priceAnnual, currency: form.currency, developer: form.developer, tags,
      });
    }
  }

  const filtered = (items || []).filter(i =>
    filter === 'all' ? true : filter === 'active' ? i.is_active : !i.is_active
  );
  const saving = createMut.isPending || updateMut.isPending;

  return (
    <>
      <PageHeader
        title="Marketplace Catalog"
        subtitle="Real listings the customer-facing Marketplace app reads directly - edits here go live immediately"
        actions={<Btn onClick={openCreate}>+ New listing</Btn>}
      />

      <div style={{ display: 'flex', gap: 6, marginBottom: 16 }}>
        {(['all', 'active', 'inactive'] as const).map(f => (
          <button key={f} onClick={() => setFilter(f)}
            style={{
              padding: '5px 12px', borderRadius: 6, fontSize: 11, fontWeight: 700, cursor: 'pointer',
              background: filter === f ? 'var(--bg-active)' : 'transparent',
              color: filter === f ? 'var(--accent-blue-text)' : 'var(--text-muted)',
              border: '1px solid var(--border-color)', textTransform: 'capitalize',
            }}>
            {f}{items ? ` (${f === 'all' ? items.length : items.filter(i => f === 'active' ? i.is_active : !i.is_active).length})` : ''}
          </button>
        ))}
      </div>

      {isLoading ? (
        <div style={{ color: 'var(--text-muted)', textAlign: 'center', padding: 40, fontSize: 11 }}>
          Loading marketplace catalog…
        </div>
      ) : isError ? (
        <div style={{
          textAlign: 'center', padding: 40, borderRadius: 10, border: '1px solid var(--border-color)',
          background: 'var(--bg-card)',
        }}>
          <div style={{ fontSize: 12, color: 'var(--accent-red-text)', fontWeight: 700, marginBottom: 6 }}>
            Couldn't load the catalog
          </div>
          <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>{(error as any)?.message || 'Unknown error'}</div>
        </div>
      ) : filtered.length === 0 ? (
        <div style={{
          textAlign: 'center', padding: 40, borderRadius: 10, border: '1px solid var(--border-color)',
          background: 'var(--bg-card)', color: 'var(--text-muted)', fontSize: 11,
        }}>
          {items?.length ? `No ${filter} listings.` : 'No marketplace listings exist yet. Create the first one.'}
        </div>
      ) : (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(300px, 1fr))', gap: 12 }}>
          {filtered.map(item => (
            <div key={item.item_id} className="card" style={{ opacity: item.is_active ? 1 : 0.6 }}>
              <div className="card-title" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start' }}>
                <span>{item.name}</span>
                <span className={`badge ${item.is_active ? 'badge-active' : 'badge-suspended'}`}>
                  {item.is_active ? 'live' : 'hidden'}
                </span>
              </div>
              <p style={{ fontSize: 11, color: 'var(--text-muted)', margin: '6px 0 4px' }}>
                {item.tagline || item.description || 'No description yet.'}
              </p>
              <div style={{ fontSize: 10, color: 'var(--text-muted)', marginBottom: 12, fontFamily: 'JetBrains Mono, monospace' }}>
                {item.slug} · {item.item_type} · min tier: {item.min_tier} · {item.install_count} installs
              </div>
              <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
                <Btn size="sm" variant="ghost" onClick={() => openEdit(item)}>Edit</Btn>
                <Btn size="sm" variant="ghost"
                  onClick={() => visibilityMut.mutate({ id: item.item_id, isActive: !item.is_active })}
                  disabled={visibilityMut.isPending}>
                  {item.is_active ? 'Hide' : 'Show'}
                </Btn>
                {item.install_count === 0 && (
                  <Btn size="sm" variant="danger"
                    onClick={() => {
                      if (confirm(`Delete "${item.name}" permanently? This can't be undone.`)) {
                        deleteMut.mutate(item.item_id);
                      }
                    }}
                    disabled={deleteMut.isPending}>
                    Delete
                  </Btn>
                )}
              </div>
            </div>
          ))}
        </div>
      )}

      <Modal open={modalOpen} onClose={closeModal} title={editing ? `Edit "${editing.name}"` : 'New marketplace listing'} width={560}>
        {!editing && (
          <>
            <FormField label="Slug" hint="Lowercase, hyphenated, permanent once created">
              <Input value={form.slug} onChange={(e: any) => setForm({ ...form, slug: e.target.value })} placeholder="whatsapp-connector" />
            </FormField>
            <FormField label="Section ID" hint="Must match an existing marketplace section">
              <Input value={form.section_id} onChange={(e: any) => setForm({ ...form, section_id: e.target.value })} placeholder="integrations" />
            </FormField>
            <FormField label="Item type">
              <Select value={form.item_type} onChange={(e: any) => setForm({ ...form, item_type: e.target.value })}>
                {ITEM_TYPES.map(t => <option key={t} value={t}>{t}</option>)}
              </Select>
            </FormField>
          </>
        )}
        <FormField label="Name">
          <Input value={form.name} onChange={(e: any) => setForm({ ...form, name: e.target.value })} placeholder="WhatsApp Connector" />
        </FormField>
        <FormField label="Tagline">
          <Input value={form.tagline} onChange={(e: any) => setForm({ ...form, tagline: e.target.value })} placeholder="One-line summary shown on the card" />
        </FormField>
        <FormField label="Description">
          <Input value={form.description} onChange={(e: any) => setForm({ ...form, description: e.target.value })} placeholder="Longer description" />
        </FormField>
        <FormField label="Icon URL">
          <Input value={form.icon_url} onChange={(e: any) => setForm({ ...form, icon_url: e.target.value })} placeholder="https://..." />
        </FormField>
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
          <FormField label="Minimum tier">
            <Select value={form.min_tier} onChange={(e: any) => setForm({ ...form, min_tier: e.target.value })}>
              {TIERS.map(t => <option key={t} value={t}>{t}</option>)}
            </Select>
          </FormField>
          <FormField label="Pricing model">
            <Select value={form.pricing_model} onChange={(e: any) => setForm({ ...form, pricing_model: e.target.value })}>
              <option value="included">included</option>
              <option value="addon">addon</option>
              <option value="usage_based">usage_based</option>
              <option value="pack">pack</option>
            </Select>
          </FormField>
        </div>
        {form.pricing_model !== 'included' && (
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
            <FormField label="Price / month (KES)">
              <Input value={form.price_monthly} onChange={(e: any) => setForm({ ...form, price_monthly: e.target.value })} type="number" placeholder="0" />
            </FormField>
            <FormField label="Price / year (KES)">
              <Input value={form.price_annual} onChange={(e: any) => setForm({ ...form, price_annual: e.target.value })} type="number" placeholder="0" />
            </FormField>
          </div>
        )}
        <FormField label="Tags" hint="Comma-separated">
          <Input value={form.tags} onChange={(e: any) => setForm({ ...form, tags: e.target.value })} placeholder="payments, whatsapp, support" />
        </FormField>
        <div style={{ display: 'flex', gap: 8, marginTop: 18, justifyContent: 'flex-end' }}>
          <Btn variant="ghost" onClick={closeModal} disabled={saving}>Cancel</Btn>
          <Btn onClick={submit} disabled={saving || !form.name || (!editing && (!form.slug || !form.section_id))}>
            {saving ? 'Saving…' : editing ? 'Save changes' : 'Create listing'}
          </Btn>
        </div>
      </Modal>
    </>
  );
}
