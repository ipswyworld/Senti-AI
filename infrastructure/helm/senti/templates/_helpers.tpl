{{/* infrastructure/helm/senti/templates/_helpers.tpl */}}
{{- define "senti.labels" -}}
app: control-plane
app.kubernetes.io/name: senti
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{- end -}}
