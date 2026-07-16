// ui/mobile/TableBlock.tsx
import React, { useState, useMemo } from 'react';
import { View, Text, TextInput, StyleSheet, ScrollView, TouchableOpacity } from 'react-native';
import { TableBlock as TableBlockT } from './types';

export function TableBlock({ block }: { block: TableBlockT }) {
  const { title, columns, rows } = block;

  const [sortKey, setSortKey] = useState<string | null>(null);
  const [sortDirection, setSortDirection] = useState<'asc' | 'desc'>('asc');
  const [searchTerm, setSearchTerm] = useState('');
  const [currentPage, setCurrentPage] = useState(1);
  const [pageSize, setPageSize] = useState(5);

  const handleSort = (key: string) => {
    if (sortKey === key) {
      if (sortDirection === 'asc') {
        setSortDirection('desc');
      } else {
        setSortKey(null);
      }
    } else {
      setSortKey(key);
      setSortDirection('asc');
    }
    setCurrentPage(1);
  };

  const filteredRows = useMemo(() => {
    if (!searchTerm.trim()) return rows;
    const lowerSearch = searchTerm.toLowerCase();
    return rows.filter(row =>
      columns.some(col => {
        const val = row[col];
        if (val === null || val === undefined) return false;
        return String(val).toLowerCase().includes(lowerSearch);
      })
    );
  }, [rows, columns, searchTerm]);

  const sortedRows = useMemo(() => {
    if (!sortKey) return filteredRows;
    const sorted = [...filteredRows];
    sorted.sort((a, b) => {
      const aVal = a[sortKey];
      const bVal = b[sortKey];

      if (aVal === bVal) return 0;
      if (aVal === null || aVal === undefined) return 1;
      if (bVal === null || bVal === undefined) return -1;

      if (typeof aVal === 'number' && typeof bVal === 'number') {
        return sortDirection === 'asc' ? aVal - bVal : bVal - aVal;
      }

      return sortDirection === 'asc'
        ? String(aVal).localeCompare(String(bVal))
        : String(bVal).localeCompare(String(aVal));
    });
    return sorted;
  }, [filteredRows, sortKey, sortDirection]);

  const paginatedRows = useMemo(() => {
    const startIndex = (currentPage - 1) * pageSize;
    return sortedRows.slice(startIndex, startIndex + pageSize);
  }, [sortedRows, currentPage, pageSize]);

  const totalPages = Math.max(Math.ceil(sortedRows.length / pageSize), 1);

  return (
    <View style={styles.container}>
      <Text style={styles.title}>{title}</Text>

      {/* Search Input */}
      <TextInput
        placeholder="Filter table..."
        placeholderTextColor="#94A3B8"
        value={searchTerm}
        onChangeText={val => {
          setSearchTerm(val);
          setCurrentPage(1);
        }}
        style={styles.searchInput}
      />

      {/* Table Grid inside Horizontal Scroll */}
      <ScrollView horizontal showsHorizontalScrollIndicator={true} style={styles.horizontalScroll}>
        <View style={styles.tableBody}>
          {/* Header Row */}
          <View style={styles.thRow}>
            {columns.map(col => {
              const isSorted = sortKey === col;
              return (
                <TouchableOpacity
                  key={col}
                  activeOpacity={0.7}
                  onPress={() => handleSort(col)}
                  style={[styles.thCell, isSorted && styles.sortedHeader]}
                >
                  <Text style={styles.thText}>
                    {col}{' '}
                    <Text style={styles.sortIndicator}>
                      {!isSorted ? '↕' : sortDirection === 'asc' ? '▲' : '▼'}
                    </Text>
                  </Text>
                </TouchableOpacity>
              );
            })}
          </View>

          {/* Data Rows */}
          {paginatedRows.length === 0 ? (
            <View style={styles.emptyContainer}>
              <Text style={styles.emptyText}>No records found</Text>
            </View>
          ) : (
            paginatedRows.map((row, rIdx) => (
              <View
                key={rIdx}
                style={[
                  styles.tdRow,
                  { backgroundColor: rIdx % 2 === 0 ? '#ffffff' : '#F8FAFC' },
                ]}
              >
                {columns.map(col => {
                  const val = row[col];
                  const displayStr =
                    val === null || val === undefined
                      ? '-'
                      : typeof val === 'object'
                      ? JSON.stringify(val)
                      : String(val);

                  return (
                    <View key={col} style={styles.tdCell}>
                      <Text style={styles.tdText} numberOfLines={1}>
                        {displayStr}
                      </Text>
                    </View>
                  );
                })}
              </View>
            ))
          )}
        </View>
      </ScrollView>

      {/* Pagination Bar */}
      <View style={styles.pagination}>
        <Text style={styles.pagInfo}>
          {sortedRows.length === 0 ? 0 : (currentPage - 1) * pageSize + 1} -{' '}
          {Math.min(currentPage * pageSize, sortedRows.length)} of {sortedRows.length}
        </Text>

        <View style={styles.controls}>
          <TouchableOpacity
            disabled={currentPage === 1}
            onPress={() => setCurrentPage(prev => Math.max(prev - 1, 1))}
            style={[styles.pageBtn, currentPage === 1 && styles.disabledBtn]}
          >
            <Text style={styles.btnText}>Prev</Text>
          </TouchableOpacity>

          <Text style={styles.pageDisplay}>
            {currentPage}/{totalPages}
          </Text>

          <TouchableOpacity
            disabled={currentPage === totalPages}
            onPress={() => setCurrentPage(prev => Math.min(prev + 1, totalPages))}
            style={[styles.pageBtn, currentPage === totalPages && styles.disabledBtn]}
          >
            <Text style={styles.btnText}>Next</Text>
          </TouchableOpacity>
        </View>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    backgroundColor: '#ffffff',
    borderWidth: 1,
    borderColor: '#E2E8F0',
    borderRadius: 12,
    padding: 16,
    marginVertical: 6,
  },
  title: {
    fontSize: 14,
    fontWeight: '700',
    color: '#1E293B',
    marginBottom: 10,
  },
  searchInput: {
    borderWidth: 1,
    borderColor: '#CBD5E1',
    borderRadius: 6,
    paddingVertical: 6,
    paddingHorizontal: 12,
    fontSize: 12,
    color: '#334155',
    backgroundColor: '#F8FAFC',
    marginBottom: 12,
  },
  horizontalScroll: {
    borderWidth: 1,
    borderColor: '#E2E8F0',
    borderRadius: 8,
  },
  tableBody: {
    flexDirection: 'column',
  },
  thRow: {
    flexDirection: 'row',
    borderBottomWidth: 1,
    borderColor: '#E2E8F0',
  },
  thCell: {
    paddingVertical: 10,
    paddingHorizontal: 14,
    minWidth: 110,
    backgroundColor: '#F8FAFC',
    borderRightWidth: 1,
    borderColor: '#E2E8F0',
  },
  sortedHeader: {
    backgroundColor: '#F1F5F9',
  },
  thText: {
    fontSize: 11,
    fontWeight: '600',
    color: '#475569',
    textTransform: 'capitalize',
  },
  sortIndicator: {
    fontSize: 9,
    color: '#94A3B8',
  },
  tdRow: {
    flexDirection: 'row',
    borderBottomWidth: 1,
    borderColor: '#F1F5F9',
  },
  tdCell: {
    paddingVertical: 10,
    paddingHorizontal: 14,
    minWidth: 110,
    justifyContent: 'center',
    borderRightWidth: 1,
    borderColor: '#E2E8F0',
  },
  tdText: {
    fontSize: 11,
    color: '#334155',
  },
  emptyContainer: {
    paddingVertical: 20,
    alignItems: 'center',
    justifyContent: 'center',
    minWidth: 330,
  },
  emptyText: {
    fontSize: 11,
    color: '#94A3B8',
  },
  pagination: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginTop: 12,
  },
  pagInfo: {
    fontSize: 11,
    color: '#64748B',
  },
  controls: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
  },
  pageBtn: {
    backgroundColor: '#F1F5F9',
    borderRadius: 4,
    paddingVertical: 4,
    paddingHorizontal: 10,
    borderWidth: 1,
    borderColor: '#CBD5E1',
  },
  disabledBtn: {
    opacity: 0.4,
  },
  btnText: {
    fontSize: 10,
    fontWeight: '600',
    color: '#475569',
  },
  pageDisplay: {
    fontSize: 11,
    color: '#334155',
    fontWeight: '500',
  },
});
