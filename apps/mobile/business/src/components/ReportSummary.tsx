import React, { useState } from 'react';
import { View, Text, TouchableOpacity, StyleSheet } from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { ReportSection } from '../data/staticContent';

interface ReportSummaryProps {
  summaryCards: { label: string; value: string; color: string }[];
  sections: ReportSection[];
}

export default function ReportSummary({ summaryCards, sections }: ReportSummaryProps) {
  return (
    <View style={styles.container}>
      {/* Summary cards row */}
      <View style={styles.summaryRow}>
        {summaryCards.map((card, idx) => (
          <View key={idx} style={styles.summaryCardOuter}>
            <View style={styles.summaryCardInner}>
              <View style={[styles.colorDot, { backgroundColor: card.color }]} />
              <Text style={styles.summaryLabel}>{card.label}</Text>
              <Text style={[styles.summaryValue, { color: card.color }]}>{card.value}</Text>
            </View>
          </View>
        ))}
      </View>

      {/* Expandable sections */}
      {sections.map((section, idx) => (
        <SectionRow key={idx} section={section} />
      ))}
    </View>
  );
}

function SectionRow({ section }: { section: ReportSection }) {
  const [expanded, setExpanded] = useState(false);

  return (
    <View style={styles.sectionOuter}>
      <View style={styles.sectionInner}>
        <TouchableOpacity
          style={styles.sectionHeader}
          onPress={() => setExpanded(!expanded)}
          activeOpacity={0.7}
          accessibilityLabel={`${expanded ? 'Collapse' : 'Expand'} ${section.label}`}
        >
          <View style={styles.sectionLeft}>
            <Ionicons
              name={expanded ? 'chevron-down' : 'chevron-forward'}
              size={16}
              color={Colors.textMuted}
            />
            <Text style={styles.sectionLabel}>{section.label}</Text>
          </View>
          <Text style={styles.sectionValue}>{section.value}</Text>
        </TouchableOpacity>

        {expanded && section.subItems && (
          <View style={styles.subItemsContainer}>
            {section.subItems.map((sub, i) => (
              <View key={i} style={styles.subItemRow}>
                <Text style={styles.subItemLabel}>{sub.label}</Text>
                <Text style={styles.subItemValue}>{sub.value}</Text>
              </View>
            ))}
          </View>
        )}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    gap: 10,
  },
  summaryRow: {
    flexDirection: 'row',
    gap: 8,
    marginBottom: 4,
  },
  summaryCardOuter: {
    flex: 1,
    backgroundColor: Colors.border,
    borderRadius: 12,
    padding: 1,
  },
  summaryCardInner: {
    backgroundColor: Colors.surface,
    borderRadius: 11,
    padding: 12,
    alignItems: 'center',
    gap: 4,
  },
  colorDot: {
    width: 6,
    height: 6,
    borderRadius: 3,
    marginBottom: 2,
  },
  summaryLabel: {
    fontSize: 10,
    fontWeight: '500',
    color: Colors.textMuted,
    textAlign: 'center',
  },
  summaryValue: {
    fontSize: 15,
    fontWeight: '700',
    letterSpacing: -0.3,
  },
  sectionOuter: {
    backgroundColor: Colors.border,
    borderRadius: 12,
    padding: 1,
  },
  sectionInner: {
    backgroundColor: Colors.surface,
    borderRadius: 11,
    overflow: 'hidden',
  },
  sectionHeader: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: 14,
  },
  sectionLeft: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    flex: 1,
  },
  sectionLabel: {
    fontSize: 14,
    fontWeight: '600',
    color: Colors.textPrimary,
  },
  sectionValue: {
    fontSize: 14,
    fontWeight: '700',
    color: Colors.textPrimary,
    letterSpacing: -0.2,
  },
  subItemsContainer: {
    paddingHorizontal: 14,
    paddingBottom: 12,
    gap: 8,
    borderTopWidth: 1,
    borderTopColor: Colors.borderLight,
    paddingTop: 10,
  },
  subItemRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  subItemLabel: {
    fontSize: 13,
    color: Colors.textMuted,
    flex: 1,
  },
  subItemValue: {
    fontSize: 13,
    fontWeight: '600',
    color: Colors.textPrimary,
  },
});
