// ui/mobile/types.ts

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
  // See ui/web/types.ts - same optional financial/simple dispatch.
  chart_style?: 'financial' | 'simple';
  // See ui/web/types.ts - optional exchange-qualified ticker for the
  // TradingView widget; absent -> honest placeholder, not a fake chart.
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
  cells: string[][];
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
