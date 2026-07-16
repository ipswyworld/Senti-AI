// ui/web/SpreadsheetBlock.tsx
import React, { useState, useEffect } from 'react';
import { SpreadsheetBlock as SpreadsheetBlockT } from './types';

// Helper: Convert column characters (A, B, C...) to index (1-based)
const colStrToNumber = (colStr: string): number => {
  let colIdx = 0;
  for (let i = 0; i < colStr.length; i++) {
    colIdx = colIdx * 26 + (colStr.charCodeAt(i) - 64);
  }
  return colIdx;
};

// Helper: Convert index (1-based) to column characters (A, B, C...)
const numberToColStr = (num: number): string => {
  let temp = num;
  let colName = '';
  while (temp > 0) {
    const modulo = (temp - 1) % 26;
    colName = String.fromCharCode(65 + modulo) + colName;
    temp = Math.floor((temp - modulo) / 26);
  }
  return colName;
};

// Get cell range list from e.g. "A1" to "B3" -> ["A1", "A2", "A3", "B1", "B2", "B3"]
const getCellRange = (start: string, end: string): string[] => {
  const startColMatch = start.match(/[A-Z]+/);
  const startRowMatch = start.match(/\d+/);
  const endColMatch = end.match(/[A-Z]+/);
  const endRowMatch = end.match(/\d+/);

  if (!startColMatch || !startRowMatch || !endColMatch || !endRowMatch) return [];

  const sColCode = colStrToNumber(startColMatch[0]);
  const sRow = parseInt(startRowMatch[0]);
  const eColCode = colStrToNumber(endColMatch[0]);
  const eRow = parseInt(endRowMatch[0]);

  const minCol = Math.min(sColCode, eColCode);
  const maxCol = Math.max(sColCode, eColCode);
  const minRow = Math.min(sRow, eRow);
  const maxRow = Math.max(sRow, eRow);

  const list: string[] = [];
  for (let col = minCol; col <= maxCol; col++) {
    const colName = numberToColStr(col);
    for (let row = minRow; row <= maxRow; row++) {
      list.push(`${colName}${row}`);
    }
  }
  return list;
};

// Retrieve evaluated cell float value
const getCellValue = (coord: string, currentGrid: string[][], visited = new Set<string>()): number => {
  const colMatch = coord.match(/[A-Z]+/);
  const rowMatch = coord.match(/\d+/);
  if (!colMatch || !rowMatch) return 0;

  const colIdx = colStrToNumber(colMatch[0]) - 1;
  const rowIdx = parseInt(rowMatch[0]) - 1;

  if (rowIdx < 0 || rowIdx >= currentGrid.length || colIdx < 0 || colIdx >= (currentGrid[0]?.length || 0)) {
    return 0;
  }

  const rawVal = currentGrid[rowIdx][colIdx] || '';
  if (rawVal.startsWith('=')) {
    const evaluated = evaluateCell(rawVal, currentGrid, visited);
    const parsed = parseFloat(evaluated);
    return isNaN(parsed) ? 0 : parsed;
  }

  const parsed = parseFloat(rawVal);
  return isNaN(parsed) ? 0 : parsed;
};

// Main Cell Evaluator
const evaluateCell = (formula: string, grid: string[][], visited = new Set<string>()): string => {
  if (!formula.startsWith('=')) return formula;

  const content = formula.substring(1).trim().toUpperCase();

  // 1. SUM Range formula: =SUM(A1:B3)
  const sumMatch = content.match(/^SUM\(([A-Z]+\d+):([A-Z]+\d+)\)$/);
  if (sumMatch) {
    const cells = getCellRange(sumMatch[1], sumMatch[2]);
    const sum = cells.reduce((acc, cell) => {
      if (visited.has(cell)) return acc;
      const nextVisited = new Set(visited);
      nextVisited.add(cell);
      return acc + getCellValue(cell, grid, nextVisited);
    }, 0);
    return String(sum);
  }

  // 2. AVERAGE Range formula: =AVERAGE(A1:B3)
  const avgMatch = content.match(/^AVERAGE\(([A-Z]+\d+):([A-Z]+\d+)\)$/);
  if (avgMatch) {
    const cells = getCellRange(avgMatch[1], avgMatch[2]);
    if (cells.length === 0) return '0';
    const sum = cells.reduce((acc, cell) => {
      if (visited.has(cell)) return acc;
      const nextVisited = new Set(visited);
      nextVisited.add(cell);
      return acc + getCellValue(cell, grid, nextVisited);
    }, 0);
    return String(sum / cells.length);
  }

  // 3. COUNT Range formula: =COUNT(A1:B3)
  const countMatch = content.match(/^COUNT\(([A-Z]+\d+):([A-Z]+\d+)\)$/);
  if (countMatch) {
    const cells = getCellRange(countMatch[1], countMatch[2]);
    return String(cells.length);
  }

  // 4. Basic math operation: =A1+B2, =A1-B1, =A1*B1, =A1/B1
  const mathMatch = content.match(/^([A-Z]+\d+)\s*([\+\-\*\/])\s*([A-Z]+\d+)$/);
  if (mathMatch) {
    const cellA = mathMatch[1];
    const op = mathMatch[2];
    const cellB = mathMatch[3];

    const valA = visited.has(cellA) ? 0 : getCellValue(cellA, grid, new Set([...visited, cellA]));
    const valB = visited.has(cellB) ? 0 : getCellValue(cellB, grid, new Set([...visited, cellB]));

    switch (op) {
      case '+': return String(valA + valB);
      case '-': return String(valA - valB);
      case '*': return String(valA * valB);
      case '/': return valB !== 0 ? String(valA / valB) : '#DIV/0!';
      default: return '0';
    }
  }

  // 5. Direct reference: =A1
  const refMatch = content.match(/^([A-Z]+\d+)$/);
  if (refMatch) {
    const cell = refMatch[1];
    return visited.has(cell) ? '0' : String(getCellValue(cell, grid, new Set([...visited, cell])));
  }

  return '#ERROR!';
};

export function SpreadsheetBlock({ block }: { block: SpreadsheetBlockT }) {
  const { title, headers, cells } = block;

  const [grid, setGrid] = useState<string[][]>([]);
  const [columnNames, setColumnNames] = useState<string[]>([]);
  const [focusedCell, setFocusedCell] = useState<{ r: number; c: number } | null>(null);

  // Initialize
  useEffect(() => {
    // Make sure cells matches column size
    const rowData = cells.map(row => {
      const padded = [...row];
      while (padded.length < headers.length) {
        padded.push('');
      }
      return padded;
    });
    setGrid(rowData);
    setColumnNames(headers);
  }, [cells, headers]);

  const handleCellChange = (r: number, c: number, val: string) => {
    setGrid(prev => {
      const copy = prev.map(row => [...row]);
      copy[r][c] = val;
      return copy;
    });
  };

  const addRow = () => {
    setGrid(prev => {
      const newRow = Array(columnNames.length).fill('');
      return [...prev, newRow];
    });
  };

  const addColumn = () => {
    setColumnNames(prev => {
      const nextColChar = numberToColStr(prev.length + 1);
      return [...prev, nextColChar];
    });
    setGrid(prev => prev.map(row => [...row, '']));
  };

  // Evaluate the entire grid to render values
  const evaluatedGrid = React.useMemo(() => {
    return grid.map((row, rIdx) =>
      row.map((cellVal, cIdx) => {
        if (cellVal.startsWith('=')) {
          const coord = `${numberToColStr(cIdx + 1)}${rIdx + 1}`;
          return evaluateCell(cellVal, grid, new Set([coord]));
        }
        return cellVal;
      })
    );
  }, [grid]);

  return (
    <div style={styles.container}>
      <div style={styles.header}>
        <h4 style={styles.title}>{title}</h4>
        <div style={styles.toolbar}>
          <button onClick={addRow} style={styles.toolBtn}>+ Row</button>
          <button onClick={addColumn} style={styles.toolBtn}>+ Column</button>
        </div>
      </div>

      <div style={styles.gridWrapper}>
        <table style={styles.table}>
          <thead>
            <tr>
              <th style={styles.indexHeader}></th>
              {columnNames.map((colName, cIdx) => (
                <th key={cIdx} style={styles.th}>
                  {colName}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {grid.map((row, rIdx) => (
              <tr key={rIdx}>
                <td style={styles.indexCell}>{rIdx + 1}</td>
                {row.map((cellVal, cIdx) => {
                  const isFocused = focusedCell?.r === rIdx && focusedCell?.c === cIdx;
                  const displayValue = evaluatedGrid[rIdx]?.[cIdx] ?? '';

                  return (
                    <td key={cIdx} style={styles.td}>
                      <input
                        type="text"
                        value={isFocused ? cellVal : displayValue}
                        onChange={e => handleCellChange(rIdx, cIdx, e.target.value)}
                        onFocus={() => setFocusedCell({ r: rIdx, c: cIdx })}
                        onBlur={() => setFocusedCell(null)}
                        style={{
                          ...styles.cellInput,
                          fontFamily: cellVal.startsWith('=') && !isFocused ? 'monospace' : 'inherit',
                          color: cellVal.startsWith('=') && !isFocused ? '#1D4ED8' : '#334155',
                          fontWeight: cellVal.startsWith('=') && !isFocused ? '600' : 'normal',
                        }}
                      />
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div style={styles.footer}>
        <span style={styles.infoText}>Double click or focus any cell to edit or enter formulas (e.g. <code>=SUM(A1:A3)</code> or <code>=A1+B1</code>)</span>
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
    marginBottom: '12px',
  },
  title: {
    margin: '0',
    fontSize: '15px',
    fontWeight: '700',
    color: '#1E293B',
  },
  toolbar: {
    display: 'flex',
    gap: '8px',
  },
  toolBtn: {
    fontSize: '11px',
    fontWeight: '600',
    padding: '4px 10px',
    borderRadius: '6px',
    border: '1px solid #CBD5E1',
    background: '#F8FAFC',
    color: '#475569',
    cursor: 'pointer',
    outline: 'none',
    transition: 'background 0.2s',
  },
  gridWrapper: {
    overflowX: 'auto' as const,
    border: '1px solid #E2E8F0',
    borderRadius: '8px',
  },
  table: {
    width: '100%',
    borderCollapse: 'collapse' as const,
    fontSize: '12px',
  },
  indexHeader: {
    width: '40px',
    backgroundColor: '#F8FAFC',
    borderRight: '1px solid #E2E8F0',
    borderBottom: '1px solid #E2E8F0',
  },
  th: {
    padding: '8px 12px',
    fontWeight: '600',
    color: '#475569',
    backgroundColor: '#F8FAFC',
    borderRight: '1px solid #E2E8F0',
    borderBottom: '1px solid #E2E8F0',
    textAlign: 'center' as const,
    minWidth: '80px',
  },
  indexCell: {
    width: '40px',
    textAlign: 'center' as const,
    backgroundColor: '#F8FAFC',
    color: '#94A3B8',
    fontWeight: '600',
    borderRight: '1px solid #E2E8F0',
    borderBottom: '1px solid #E2E8F0',
    userSelect: 'none' as const,
  },
  td: {
    padding: '0',
    borderRight: '1px solid #E2E8F0',
    borderBottom: '1px solid #E2E8F0',
  },
  cellInput: {
    width: '100%',
    boxSizing: 'border-box' as const,
    border: 'none',
    outline: 'none',
    padding: '8px 10px',
    fontSize: '12px',
    color: '#334155',
    background: 'transparent',
    textAlign: 'left' as const,
  },
  footer: {
    marginTop: '10px',
  },
  infoText: {
    fontSize: '11px',
    color: '#64748B',
  },
};
