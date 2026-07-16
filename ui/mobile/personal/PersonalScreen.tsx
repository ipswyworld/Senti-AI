// ui/mobile/personal/PersonalScreen.tsx
import React from 'react';
import { ScrollView, View, Text, StyleSheet } from 'react-native';
import { UIBlockFeed, UIBlock } from '../index';

export function PersonalScreen() {
  const personalBlocks: UIBlock[] = [
    {
      kind: 'metric',
      label: 'Personal Savings Balance (KES)',
      value: 84300.0,
      delta_pct: 12.3,
    },
    {
      kind: 'spreadsheet',
      title: 'Interactive Personal Budget Planner',
      headers: ['A', 'B', 'C', 'D'],
      cells: [
        ['Item', 'Expected Cost', 'Actual Cost', 'Difference'],
        ['Groceries', '15000', '16200', '=C2-B2'],
        ['Rent & Utilities', '35000', '35000', '=C3-B3'],
        ['Transport (Matatu/Fuel)', '8000', '6500', '=C4-B4'],
        ['Airtime & Internet', '4000', '3900', '=C5-B5'],
        ['Total', '=SUM(B2:B5)', '=SUM(C2:C5)', '=SUM(D2:D5)'],
      ],
    },
    {
      kind: 'chart',
      title: 'Monthly Expenditure Breakdown (Pie Chart)',
      chart_type: 'pie',
      series_keys: ['actual_spent'],
      points: [
        { label: 'Groceries', actual_spent: 16200 },
        { label: 'Rent & Utilities', actual_spent: 35000 },
        { label: 'Transport', actual_spent: 6500 },
        { label: 'Airtime', actual_spent: 3900 },
      ],
    },
  ];

  return (
    <ScrollView style={styles.screen} contentContainerStyle={styles.content}>
      <View style={styles.header}>
        <Text style={styles.heading}>Senti Personal Finance</Text>
        <Text style={styles.subheading}>Track cashflow, budget with interactive sheets, and plan savings goals.</Text>
      </View>
      <UIBlockFeed blocks={personalBlocks} />
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  screen: {
    flex: 1,
    backgroundColor: '#F8FAFC',
  },
  content: {
    padding: 16,
    paddingBottom: 40,
  },
  header: {
    marginBottom: 16,
    borderBottomWidth: 1,
    borderColor: '#E2E8F0',
    paddingBottom: 12,
  },
  heading: {
    fontSize: 20,
    fontWeight: '800',
    color: '#0F172A',
    marginBottom: 4,
  },
  subheading: {
    fontSize: 12,
    color: '#64748B',
  },
});
export default PersonalScreen;
