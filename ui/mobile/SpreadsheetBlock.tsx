// ui/mobile/SpreadsheetBlock.tsx
import React, { useState, useEffect, useMemo } from 'react';
import { View, Text, TextInput, StyleSheet, ScrollView, TouchableOpacity } from 'react-native';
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

// Get cell range list from e.g. "A1" to "B3"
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

  useEffect(() => {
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

  const evaluatedGrid = useMemo(() => {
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
    <View style={styles.container}>
      <View style={styles.header}>
        <Text style={styles.title}>{title}</Text>
        <View style={styles.toolbar}>
          <TouchableOpacity onPress={addRow} style={styles.toolBtn}>
            <Text style={styles.toolBtnText}>+ Row</Text>
          </TouchableOpacity>
          <TouchableOpacity onPress={addColumn} style={styles.toolBtn}>
            <Text style={styles.toolBtnText}>+ Col</Text>
          </TouchableOpacity>
        </View>
      </View>

      <ScrollView horizontal={true} showsHorizontalScrollIndicator={true} style={styles.scrollWrapper}>
        <View style={styles.gridBody}>
          {/* Column Headers */}
          <View style={styles.row}>
            <View style={styles.indexHeader} />
            {columnNames.map((colName, cIdx) => (
              <View key={cIdx} style={styles.th}>
                <Text style={styles.thText}>{colName}</Text>
              </View>
            ))}
          </View>

          {/* Rows */}
          {grid.map((row, rIdx) => (
            <View key={rIdx} style={styles.row}>
              <View style={styles.indexCell}>
                <Text style={styles.indexCellText}>{rIdx + 1}</Text>
              </View>
              {row.map((cellVal, cIdx) => {
                const isFocused = focusedCell?.r === rIdx && focusedCell?.c === cIdx;
                const displayValue = evaluatedGrid[rIdx]?.[cIdx] ?? '';

                return (
                  <View key={cIdx} style={styles.td}>
                    <TextInput
                      value={isFocused ? cellVal : displayValue}
                      onChangeText={text => handleCellChange(rIdx, cIdx, text)}
                      onFocus={() => setFocusedCell({ r: rIdx, c: cIdx })}
                      onBlur={() => setFocusedCell(null)}
                      style={[
                        styles.cellInput,
                        cellVal.startsWith('=') && !isFocused && styles.formulaText,
                      ]}
                    />
                  </View>
                );
              })}
            </View>
          ))}
        </View>
      </ScrollView>

      <View style={styles.footer}>
        <Text style={styles.footerText}>
          Enter values or formulas starting with '=' (e.g. =SUM(A1:A3))
        </Text>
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
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: 10,
  },
  title: {
    fontSize: 14,
    fontWeight: '700',
    color: '#1E293B',
  },
  toolbar: {
    flexDirection: 'row',
    gap: 6,
  },
  toolBtn: {
    backgroundColor: '#F8FAFC',
    borderWidth: 1,
    borderColor: '#CBD5E1',
    borderRadius: 4,
    paddingVertical: 3,
    paddingHorizontal: 8,
  },
  toolBtnText: {
    fontSize: 10,
    fontWeight: '600',
    color: '#475569',
  },
  scrollWrapper: {
    borderWidth: 1,
    borderColor: '#E2E8F0',
    borderRadius: 8,
  },
  gridBody: {
    flexDirection: 'column',
  },
  row: {
    flexDirection: 'row',
  },
  indexHeader: {
    width: 35,
    backgroundColor: '#F8FAFC',
    borderRightWidth: 1,
    borderBottomWidth: 1,
    borderColor: '#E2E8F0',
  },
  th: {
    width: 80,
    paddingVertical: 6,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: '#F8FAFC',
    borderRightWidth: 1,
    borderBottomWidth: 1,
    borderColor: '#E2E8F0',
  },
  thText: {
    fontSize: 11,
    fontWeight: '600',
    color: '#475569',
  },
  indexCell: {
    width: 35,
    paddingVertical: 8,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: '#F8FAFC',
    borderRightWidth: 1,
    borderBottomWidth: 1,
    borderColor: '#E2E8F0',
  },
  indexCellText: {
    fontSize: 10,
    fontWeight: '600',
    color: '#94A3B8',
  },
  td: {
    width: 80,
    borderRightWidth: 1,
    borderBottomWidth: 1,
    borderColor: '#E2E8F0',
  },
  cellInput: {
    fontSize: 11,
    paddingVertical: 6,
    paddingHorizontal: 8,
    color: '#334155',
    backgroundColor: '#ffffff',
  },
  formulaText: {
    fontWeight: '600',
    color: '#1D4ED8',
    fontFamily: 'monospace',
  },
  footer: {
    marginTop: 8,
  },
  footerText: {
    fontSize: 10,
    color: '#64748B',
  },
});
