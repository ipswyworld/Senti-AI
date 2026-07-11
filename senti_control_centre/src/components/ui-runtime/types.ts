// senti_control_centre/src/components/ui-runtime/types.ts
//
// Track 2 [Backend] #2: Senti UI Runtime — TypeScript mirror of
// core/api/src/ui_runtime.rs's `UIBlock` enum (serde's internally-tagged
// `{"kind": "table", ...}` representation). Kept as a hand-written
// mirror rather than a codegen step — this workspace has no existing
// Rust->TS type generation pipeline, and a 6-variant enum is small
// enough that hand-sync is honest and low-risk; if UIBlock grows
// significantly, generating this from the Rust source becomes worth it.

export type ChartType = 'line' | 'bar' | 'area';

export interface TableBlock {
  kind:    'table';
  title:   string;
  columns: string[];
  rows:    Record<string, unknown>[];
}

export interface ChartBlockData {
  kind:        'chart';
  title:       string;
  chart_type:  ChartType;
  series_keys: string[];
  points:      Record<string, unknown>[];
}

export interface MetricBlock {
  kind:      'metric';
  label:     string;
  value:     number;
  delta_pct: number | null;
}

export interface FormField {
  key:         string;
  label:       string;
  field_type:  'text' | 'number' | 'date' | 'select' | 'boolean';
  required:    boolean;
  options:     string[] | null;
}

export interface FormBlock {
  kind:              'form';
  title:             string;
  fields:            FormField[];
  submit_action_ref: string;
}

export interface FileArtifactBlock {
  kind:          'file_artifact';
  tool_name:     string;
  filename:      string;
  format:        string;
  size_kb:       number;
  download_url:  string;
}

export interface TextBlock {
  kind:    'text';
  content: string;
}

export type UIBlock = TableBlock | ChartBlockData | MetricBlock | FormBlock | FileArtifactBlock | TextBlock;
