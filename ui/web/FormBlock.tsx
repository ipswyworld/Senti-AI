// ui/web/FormBlock.tsx
import React, { useState } from 'react';
import { FormBlock as FormBlockT } from './types';

export function FormBlock({ block }: { block: FormBlockT }) {
  const { title, fields, submit_action_ref } = block;

  const [values, setValues] = useState<Record<string, any>>({});
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [submitSuccess, setSubmitSuccess] = useState<string | null>(null);

  const handleFieldChange = (key: string, val: any) => {
    setValues(prev => ({ ...prev, [key]: val }));
    // Clear validation error on change
    if (errors[key]) {
      setErrors(prev => {
        const copy = { ...prev };
        delete copy[key];
        return copy;
      });
    }
  };

  const validate = (): boolean => {
    const newErrors: Record<string, string> = {};

    fields.forEach(field => {
      const val = values[field.key];

      // 1. Required Check
      if (field.required) {
        if (val === undefined || val === null || String(val).trim() === '' || (field.field_type === 'boolean' && val !== true && val !== false)) {
          newErrors[field.key] = `${field.label} is required`;
          return;
        }
      }

      // 2. Type Validations
      if (val !== undefined && val !== null && String(val).trim() !== '') {
        if (field.field_type === 'number') {
          if (isNaN(Number(val))) {
            newErrors[field.key] = `${field.label} must be a valid number`;
          }
        } else if (field.field_type === 'date') {
          const date = Date.parse(String(val));
          if (isNaN(date)) {
            newErrors[field.key] = `${field.label} must be a valid date`;
          }
        } else if (field.field_type === 'select' && field.options) {
          if (!field.options.includes(String(val))) {
            newErrors[field.key] = `${field.label} contains an invalid option`;
          }
        }
      }
    });

    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    setSubmitSuccess(null);

    if (validate()) {
      setIsSubmitting(true);
      // Simulate submission of form data
      setTimeout(() => {
        setIsSubmitting(false);
        setSubmitSuccess(`Form submitted successfully to '${submit_action_ref}'!`);
        console.log(`Submitted Form Block [${submit_action_ref}] data:`, values);
      }, 1000);
    }
  };

  return (
    <div style={styles.container}>
      <h4 style={styles.title}>{title}</h4>

      {submitSuccess && (
        <div style={styles.successAlert}>
          <span style={styles.successIcon}>✓</span>
          <span>{submitSuccess}</span>
        </div>
      )}

      <form onSubmit={handleSubmit} style={styles.form}>
        {fields.map(field => {
          const hasError = !!errors[field.key];
          const val = values[field.key] ?? '';

          return (
            <div key={field.key} style={styles.formGroup}>
              <label style={styles.label}>
                {field.label}
                {field.required && <span style={styles.requiredStar}> *</span>}
              </label>

              {field.field_type === 'select' ? (
                <select
                  value={val}
                  onChange={e => handleFieldChange(field.key, e.target.value)}
                  style={{
                    ...styles.input,
                    borderColor: hasError ? '#EF4444' : '#CBD5E1',
                  }}
                >
                  <option value="">Select option...</option>
                  {field.options?.map(opt => (
                    <option key={opt} value={opt}>
                      {opt}
                    </option>
                  ))}
                </select>
              ) : field.field_type === 'boolean' ? (
                <div style={styles.checkboxContainer}>
                  <input
                    type="checkbox"
                    checked={!!val}
                    onChange={e => handleFieldChange(field.key, e.target.checked)}
                    style={styles.checkbox}
                  />
                  <span style={styles.checkboxLabel}>Enable {field.label}</span>
                </div>
              ) : (
                <input
                  type={field.field_type === 'number' ? 'number' : field.field_type === 'date' ? 'date' : 'text'}
                  value={val}
                  onChange={e => handleFieldChange(field.key, e.target.value)}
                  style={{
                    ...styles.input,
                    borderColor: hasError ? '#EF4444' : '#CBD5E1',
                  }}
                />
              )}

              {hasError && <span style={styles.errorText}>{errors[field.key]}</span>}
            </div>
          );
        })}

        <button
          type="submit"
          disabled={isSubmitting}
          style={{
            ...styles.submitBtn,
            backgroundColor: isSubmitting ? '#94A3B8' : '#3B7FFF',
          }}
        >
          {isSubmitting ? 'Submitting...' : `Submit (${submit_action_ref})`}
        </button>
      </form>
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
  title: {
    margin: '0 0 16px 0',
    fontSize: '15px',
    fontWeight: '700',
    color: '#1E293B',
  },
  successAlert: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    background: '#DCFCE7',
    color: '#166534',
    border: '1px solid #BBF7D0',
    borderRadius: '6px',
    padding: '10px 14px',
    fontSize: '12px',
    marginBottom: '16px',
  },
  successIcon: {
    fontWeight: 'bold',
  },
  form: {
    display: 'flex',
    flexDirection: 'column' as const,
    gap: '12px',
  },
  formGroup: {
    display: 'flex',
    flexDirection: 'column' as const,
    gap: '4px',
  },
  label: {
    fontSize: '11px',
    fontWeight: '600',
    color: '#475569',
  },
  requiredStar: {
    color: '#EF4444',
  },
  input: {
    fontSize: '12px',
    padding: '8px 12px',
    borderRadius: '6px',
    border: '1px solid',
    outline: 'none',
    color: '#334155',
    background: '#ffffff',
    transition: 'border-color 0.2s',
  },
  checkboxContainer: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    margin: '4px 0',
  },
  checkbox: {
    width: '14px',
    height: '14px',
    cursor: 'pointer',
  },
  checkboxLabel: {
    fontSize: '12px',
    color: '#334155',
  },
  errorText: {
    fontSize: '10px',
    color: '#EF4444',
    fontWeight: '500',
  },
  submitBtn: {
    color: '#ffffff',
    border: 'none',
    borderRadius: '6px',
    padding: '10px 16px',
    fontSize: '12px',
    fontWeight: '600',
    cursor: 'pointer',
    marginTop: '6px',
    transition: 'background-color 0.2s',
  },
};
