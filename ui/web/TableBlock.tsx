// ui/web/TableBlock.tsx
import React, { useState, useMemo } from 'react';
import { TableBlock as TableBlockT } from './types';

export function TableBlock({ block }: { block: TableBlockT }) {
  const { title, columns, rows } = block;

  const [sortKey, setSortKey] = useState<string | null>(null);
  const [sortDirection, setSortDirection] = useState<'asc' | 'desc'>('asc');
  const [searchTerm, setSearchTerm] = useState('');
  const [currentPage, setCurrentPage] = useState(1);
  const [pageSize, setPageSize] = useState(5);

  // Reset pagination on search
  const handleSearchChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setSearchTerm(e.target.value);
    setCurrentPage(1);
  };

  // Sort handler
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

  // Filtered rows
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

  // Sorted rows
  const sortedRows = useMemo(() => {
    if (!sortKey) return filteredRows;
    const sorted = [...filteredRows];
    sorted.sort((a, b) => {
      const aVal = a[sortKey];
      const bVal = b[sortKey];

      if (aVal === bVal) return 0;
      if (aVal === null || aVal === undefined) return 1;
      if (bVal === null || bVal === undefined) return -1;

      // Handle numbers
      if (typeof aVal === 'number' && typeof bVal === 'number') {
        return sortDirection === 'asc' ? aVal - bVal : bVal - aVal;
      }

      // Default string comparison
      return sortDirection === 'asc'
        ? String(aVal).localeCompare(String(bVal))
        : String(bVal).localeCompare(String(aVal));
    });
    return sorted;
  }, [filteredRows, sortKey, sortDirection]);

  // Paginated rows
  const paginatedRows = useMemo(() => {
    const startIndex = (currentPage - 1) * pageSize;
    return sortedRows.slice(startIndex, startIndex + pageSize);
  }, [sortedRows, currentPage, pageSize]);

  const totalPages = Math.max(Math.ceil(sortedRows.length / pageSize), 1);

  return (
    <div style={styles.container}>
      <div style={styles.header}>
        <h4 style={styles.title}>{title}</h4>
        <input
          type="text"
          placeholder="Filter table..."
          value={searchTerm}
          onChange={handleSearchChange}
          style={styles.searchInput}
        />
      </div>

      <div style={styles.tableWrapper}>
        <table style={styles.table}>
          <thead>
            <tr>
              {columns.map(col => {
                const isSorted = sortKey === col;
                return (
                  <th
                    key={col}
                    onClick={() => handleSort(col)}
                    style={{
                      ...styles.th,
                      backgroundColor: isSorted ? '#F1F5F9' : '#F8FAFC',
                    }}
                  >
                    <div style={styles.headerCell}>
                      <span style={styles.headerText}>{col}</span>
                      <span style={styles.sortIndicator}>
                        {!isSorted ? '↕' : sortDirection === 'asc' ? '▲' : '▼'}
                      </span>
                    </div>
                  </th>
                );
              })}
            </tr>
          </thead>
          <tbody>
            {paginatedRows.length === 0 ? (
              <tr>
                <td colSpan={columns.length} style={styles.emptyCell}>
                  No matching records found.
                </td>
              </tr>
            ) : (
              paginatedRows.map((row, idx) => (
                <tr key={idx} style={idx % 2 === 0 ? styles.trEven : styles.trOdd}>
                  {columns.map(col => {
                    const val = row[col];
                    return (
                      <td key={col} style={styles.td}>
                        {val === null || val === undefined
                          ? '-'
                          : typeof val === 'object'
                          ? JSON.stringify(val)
                          : String(val)}
                      </td>
                    );
                  })}
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>

      {/* Pagination Controls */}
      <div style={styles.pagination}>
        <div style={styles.pagInfo}>
          Showing {sortedRows.length === 0 ? 0 : (currentPage - 1) * pageSize + 1} to{' '}
          {Math.min(currentPage * pageSize, sortedRows.length)} of {sortedRows.length} entries
        </div>

        <div style={styles.paginationControls}>
          <div style={styles.sizeSelectorWrapper}>
            <label style={styles.selectLabel}>Per page:</label>
            <select
              value={pageSize}
              onChange={e => {
                setPageSize(Number(e.target.value));
                setCurrentPage(1);
              }}
              style={styles.select}
            >
              {[5, 10, 20, 50].map(size => (
                <option key={size} value={size}>
                  {size}
                </option>
              ))}
            </select>
          </div>

          <div style={styles.btnGroup}>
            <button
              onClick={() => setCurrentPage(1)}
              disabled={currentPage === 1}
              style={{ ...styles.pageBtn, opacity: currentPage === 1 ? 0.4 : 1 }}
            >
              «
            </button>
            <button
              onClick={() => setCurrentPage(prev => Math.max(prev - 1, 1))}
              disabled={currentPage === 1}
              style={{ ...styles.pageBtn, opacity: currentPage === 1 ? 0.4 : 1 }}
            >
              ‹
            </button>
            <span style={styles.pageDisplay}>
              Page {currentPage} of {totalPages}
            </span>
            <button
              onClick={() => setCurrentPage(prev => Math.min(prev + 1, totalPages))}
              disabled={currentPage === totalPages}
              style={{ ...styles.pageBtn, opacity: currentPage === totalPages ? 0.4 : 1 }}
            >
              ›
            </button>
            <button
              onClick={() => setCurrentPage(totalPages)}
              disabled={currentPage === totalPages}
              style={{ ...styles.pageBtn, opacity: currentPage === totalPages ? 0.4 : 1 }}
            >
              »
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

const styles = {
  container: {
    fontFamily: 'system-ui, -apple-system, sans-serif',
    background: '#ffffff',
    border: '1px solid #E2E8F0',
    borderRadius: '12px',
    padding: '18px',
    boxShadow: '0 2px 8px rgba(0,0,0,0.04)',
    margin: '12px 0',
  },
  header: {
    display: 'flex',
    justifyContent: 'space-between',
    alignItems: 'center',
    flexWrap: 'wrap' as const,
    gap: '10px',
    marginBottom: '14px',
  },
  title: {
    margin: '0',
    fontSize: '15px',
    fontWeight: '700',
    color: '#1E293B',
  },
  searchInput: {
    fontSize: '12px',
    padding: '6px 12px',
    borderRadius: '6px',
    border: '1px solid #CBD5E1',
    outline: 'none',
    width: '200px',
    color: '#334155',
  },
  tableWrapper: {
    overflowX: 'auto' as const,
    border: '1px solid #E2E8F0',
    borderRadius: '8px',
  },
  table: {
    width: '100%',
    borderCollapse: 'collapse' as const,
    textAlign: 'left' as const,
    fontSize: '12px',
  },
  th: {
    padding: '10px 14px',
    fontWeight: '600',
    color: '#475569',
    cursor: 'pointer',
    borderBottom: '1px solid #E2E8F0',
    userSelect: 'none' as const,
  },
  headerCell: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: '8px',
  },
  headerText: {
    textTransform: 'capitalize' as const,
  },
  sortIndicator: {
    fontSize: '9px',
    color: '#94A3B8',
  },
  trEven: {
    backgroundColor: '#ffffff',
    borderBottom: '1px solid #F1F5F9',
  },
  trOdd: {
    backgroundColor: '#F8FAFC',
    borderBottom: '1px solid #F1F5F9',
  },
  td: {
    padding: '10px 14px',
    color: '#334155',
    maxWidth: '220px',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap' as const,
  },
  emptyCell: {
    padding: '24px',
    textAlign: 'center' as const,
    color: '#64748B',
  },
  pagination: {
    display: 'flex',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginTop: '14px',
    fontSize: '11px',
    color: '#64748B',
    flexWrap: 'wrap' as const,
    gap: '12px',
  },
  pagInfo: {
    fontWeight: '500',
  },
  paginationControls: {
    display: 'flex',
    alignItems: 'center',
    gap: '14px',
  },
  sizeSelectorWrapper: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
  },
  selectLabel: {
    fontWeight: '500',
  },
  select: {
    fontSize: '11px',
    padding: '4px 6px',
    borderRadius: '4px',
    border: '1px solid #CBD5E1',
    background: '#ffffff',
    outline: 'none',
    color: '#334155',
  },
  btnGroup: {
    display: 'flex',
    alignItems: 'center',
    border: '1px solid #CBD5E1',
    borderRadius: '6px',
    background: '#ffffff',
    overflow: 'hidden',
  },
  pageBtn: {
    border: 'none',
    background: 'none',
    padding: '5px 10px',
    cursor: 'pointer',
    fontSize: '12px',
    color: '#475569',
    outline: 'none',
    fontWeight: 'bold',
    transition: 'background 0.2s',
    '&:hover': {
      backgroundColor: '#F1F5F9',
    },
  },
  pageDisplay: {
    padding: '0 8px',
    borderLeft: '1px solid #E2E8F0',
    borderRight: '1px solid #E2E8F0',
    fontSize: '11px',
    color: '#334155',
    fontWeight: '500',
  },
};
