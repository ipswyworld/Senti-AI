import React, { useEffect, useState, useCallback } from 'react';
import {
  View,
  Text,
  SafeAreaView,
  ScrollView,
  TouchableOpacity,
  StatusBar,
  RefreshControl,
} from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { getLedgerSummary, LedgerSummary } from '../lib/api';
import { DAY_MS, savedGet, savedLabel } from '../lib/savedReads';

// Real gap closed (task #248 follow-up): this previously rendered a
// static mockData `reportData` object with fabricated P&L/Balance
// Sheet/Cash Flow figures, a fake "Updated 2h ago" timestamp, a
// no-op export button that just showed an Alert claiming a report was
// "being compiled", and a specific false compliance claim ("Payroll
// deductions are auto-matched against registered KRA PAYE tax
// schedules" - nothing in this codebase does that). Replaced with real
// P&L and Balance Sheet totals computed from gl_accounts +
// gl_journal_lines (core/api's get_ledger_summary, verified live
// against the DB with a real double-entry test case before wiring
// this). Cash Flow is honestly omitted - the current schema doesn't
// categorize entries into operating/investing/financing activities,
// so a real cash flow statement isn't computable yet; showing one
// would mean fabricating it again.

function Kes(n: number) {
  const sign = n < 0 ? '-' : '';
  return `${sign}KES ${Math.abs(n).toLocaleString(undefined, { maximumFractionDigits: 0 })}`;
}

function SummaryCard({ label, value, color }: { label: string; value: string; color: string }) {
  return (
    <View className="flex-1 min-w-[45%] p-4 rounded-2xl border" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
      <View className="w-2 h-2 rounded-full mb-2" style={{ backgroundColor: color }} />
      <Text className="text-[11px] font-semibold" style={{ color: Colors.textMuted }}>{label}</Text>
      <Text className="text-base font-extrabold mt-0.5" style={{ color }}>{value}</Text>
    </View>
  );
}

export default function ReportsScreen() {
  const [tab, setTab] = useState<'pnl' | 'balance'>('pnl');
  const [summary, setSummary] = useState<LedgerSummary | null>(null);
  const [savedAt, setSavedAt] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  const load = useCallback(() => {
    setLoading(true);
    setError('');
    savedGet('ledger_summary', DAY_MS, getLedgerSummary)
      .then((read) => { setSummary(read.data); setSavedAt(read.savedAt); })
      .catch((err) => setError(err.message || 'Failed to load'))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => { load(); }, [load]);

  const tabs: { id: 'pnl' | 'balance'; label: string }[] = [
    { id: 'pnl', label: 'P&L Statement' },
    { id: 'balance', label: 'Balance Sheet' },
  ];

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      <StatusBar barStyle="dark-content" />

      <View className="px-6 py-4 flex-row justify-between items-center border-b" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
        <View>
          <Text className="text-xs font-semibold uppercase tracking-wider" style={{ color: Colors.textMuted }}>Financial Intelligence</Text>
          <Text className="text-xl font-extrabold tracking-tight" style={{ color: Colors.textPrimary }}>Company Reports</Text>
        </View>
      </View>

      <View className="px-6 pt-5 pb-3">
        <View className="flex-row p-1 rounded-xl border" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
          {tabs.map((t) => {
            const isActive = t.id === tab;
            return (
              <TouchableOpacity
                key={t.id}
                onPress={() => setTab(t.id)}
                activeOpacity={0.8}
                className="flex-1 py-2.5 rounded-lg items-center justify-center"
                style={{ backgroundColor: isActive ? Colors.primary : 'transparent' }}
              >
                <Text className="text-xs font-bold" style={{ color: isActive ? Colors.textOnPrimary : Colors.textMuted }}>
                  {t.label}
                </Text>
              </TouchableOpacity>
            );
          })}
        </View>
      </View>

      <ScrollView
        className="flex-1 px-6"
        contentContainerStyle={{ paddingBottom: 30, paddingTop: 10, gap: 12 }}
        refreshControl={<RefreshControl refreshing={loading} onRefresh={load} />}
      >
        {summary && (
          <Text className="text-[11px] font-semibold" style={{ color: Colors.textMuted }}>
            As of {new Date(summary.as_of).toLocaleString()}
          </Text>
        )}

        {savedAt !== null && !error && (
          <Text className="text-xs" style={{ color: Colors.textMuted }}>{savedLabel(savedAt)}</Text>
        )}

        {error ? (
          <Text className="text-xs" style={{ color: Colors.danger }}>{error}</Text>
        ) : !summary ? (
          <Text className="text-xs" style={{ color: Colors.textMuted }}>Loading…</Text>
        ) : tab === 'pnl' ? (
          <View className="flex-row flex-wrap gap-3">
            <SummaryCard label="Revenue" value={Kes(summary.revenue)} color={Colors.success} />
            <SummaryCard label="Expenses" value={Kes(summary.expenses)} color={Colors.danger} />
            <SummaryCard
              label="Net Income"
              value={Kes(summary.net_income)}
              color={summary.net_income >= 0 ? Colors.success : Colors.danger}
            />
          </View>
        ) : (
          <View className="flex-row flex-wrap gap-3">
            <SummaryCard label="Assets" value={Kes(summary.assets)} color={Colors.info} />
            <SummaryCard label="Liabilities" value={Kes(summary.liabilities)} color={Colors.warning} />
            <SummaryCard label="Equity" value={Kes(summary.equity)} color={Colors.primary} />
          </View>
        )}

        <View
          className="p-4 rounded-xl border-dashed border mt-2"
          style={{ borderColor: Colors.primaryLight, backgroundColor: Colors.borderLight + '50' }}
        >
          <View className="flex-row items-center gap-2 mb-1">
            <Ionicons name="information-circle-outline" size={14} color={Colors.primary} />
            <Text className="text-xs font-bold" style={{ color: Colors.primary }}>About these figures</Text>
          </View>
          <Text className="text-xs leading-relaxed" style={{ color: Colors.textMuted }}>
            Computed directly from your workspace's real double-entry ledger. Cash flow statements and
            statutory tax-compliance checks aren't available yet - they'll be added once those categorizations
            are built.
          </Text>
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}
