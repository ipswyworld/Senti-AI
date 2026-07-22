// ui/web/types.ts

export type ChartType = 'line' | 'bar' | 'pie';

export interface TableBlock {
  kind: 'table';
  title: string;
  columns: string[];
  rows: Record<string, any>[];
}

export interface ChartBlockData {
  kind: 'chart';
  title: string;
  chart_type: ChartType;
  series_keys: string[];
  points: Record<string, any>[];
  // Optional: 'financial' routes to the TradingView Charting Library
  // (candlesticks/indicators, markets.chart tool only); absent or
  // 'simple' renders via the generic Recharts renderer. See
  // apps/web/personal/src/components/blocks/BlockRenderer.jsx.
  chart_style?: 'financial' | 'simple';
  // Optional exchange-qualified ticker (e.g. "FX:USDKES", "NASDAQ:AAPL")
  // for the TradingView Advanced Real-Time Chart embed used when
  // chart_style === 'financial'. If absent, the financial renderer falls
  // back to an honest "not available yet" placeholder instead of
  // rendering a broken/empty widget.
  symbol?: string;
}

export interface MetricBlock {
  kind: 'metric';
  label: string;
  value: number;
  delta_pct: number | null;
}

export interface FormField {
  key: string;
  label: string;
  field_type: 'text' | 'number' | 'date' | 'select' | 'boolean';
  required: boolean;
  options: string[] | null;
}

export interface FormBlock {
  kind: 'form';
  title: string;
  fields: FormField[];
  submit_action_ref: string;
}

export interface SpreadsheetBlock {
  kind: 'spreadsheet';
  title: string;
  headers: string[];
  cells: string[][]; // 2D array representing rows and columns
}

export interface FileArtifactBlock {
  kind: 'file_artifact';
  tool_name: string;
  filename: string;
  format: string;
  size_kb: number;
  download_url: string;
}

export interface TextBlock {
  kind: 'text';
  content: string;
}

export type UIBlock =
  | TableBlock
  | ChartBlockData
  | MetricBlock
  | FormBlock
  | SpreadsheetBlock
  | FileArtifactBlock
  | TextBlock;
