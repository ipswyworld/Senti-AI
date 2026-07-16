// ui/mobile/FormBlock.tsx
import React, { useState } from 'react';
import { View, Text, TextInput, Switch, StyleSheet, TouchableOpacity, ScrollView } from 'react-native';
import { FormBlock as FormBlockT } from './types';

export function FormBlock({ block }: { block: FormBlockT }) {
  const { title, fields, submit_action_ref } = block;

  const [values, setValues] = useState<Record<string, any>>({});
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [submitSuccess, setSubmitSuccess] = useState<string | null>(null);

  const handleFieldChange = (key: string, val: any) => {
    setValues(prev => ({ ...prev, [key]: val }));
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

      if (field.required) {
        if (val === undefined || val === null || String(val).trim() === '' || (field.field_type === 'boolean' && val !== true && val !== false)) {
          newErrors[field.key] = `${field.label} is required`;
          return;
        }
      }

      if (val !== undefined && val !== null && String(val).trim() !== '') {
        if (field.field_type === 'number') {
          if (isNaN(Number(val))) {
            newErrors[field.key] = `${field.label} must be a valid number`;
          }
        } else if (field.field_type === 'date') {
          const date = Date.parse(String(val));
          if (isNaN(date)) {
            newErrors[field.key] = 'Must be a valid date format';
          }
        }
      }
    });

    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };

  const handleSubmit = () => {
    setSubmitSuccess(null);

    if (validate()) {
      setIsSubmitting(true);
      setTimeout(() => {
        setIsSubmitting(false);
        setSubmitSuccess('Form submitted successfully!');
        console.log(`Submitted Mobile Form [${submit_action_ref}]:`, values);
      }, 1000);
    }
  };

  return (
    <View style={styles.container}>
      <Text style={styles.title}>{title}</Text>

      {submitSuccess && (
        <View style={styles.successAlert}>
          <Text style={styles.successText}>✓ {submitSuccess}</Text>
        </View>
      )}

      {fields.map(field => {
        const hasError = !!errors[field.key];
        const val = values[field.key] ?? '';

        return (
          <View key={field.key} style={styles.formGroup}>
            <Text style={styles.label}>
              {field.label}
              {field.required && <Text style={styles.requiredStar}> *</Text>}
            </Text>

            {field.field_type === 'select' ? (
              // Option Tags selection for mobile instead of native Select dropdown (much more tactile)
              <View style={styles.selectGrid}>
                {field.options?.map(opt => {
                  const isSelected = val === opt;
                  return (
                    <TouchableOpacity
                      key={opt}
                      activeOpacity={0.8}
                      onPress={() => handleFieldChange(field.key, opt)}
                      style={[
                        styles.selectOptionBtn,
                        isSelected && styles.selectOptionBtnSelected,
                      ]}
                    >
                      <Text
                        style={[
                          styles.selectOptionText,
                          isSelected && styles.selectOptionTextSelected,
                        ]}
                      >
                        {opt}
                      </Text>
                    </TouchableOpacity>
                  );
                })}
              </View>
            ) : field.field_type === 'boolean' ? (
              <View style={styles.switchContainer}>
                <Text style={styles.switchText}>Enable {field.label}</Text>
                <Switch
                  value={!!val}
                  onValueChange={checked => handleFieldChange(field.key, checked)}
                  trackColor={{ false: '#CBD5E1', true: '#3B7FFF' }}
                  thumbColor="#ffffff"
                />
              </View>
            ) : (
              <TextInput
                value={String(val)}
                onChangeText={text => handleFieldChange(field.key, text)}
                placeholder={field.field_type === 'date' ? 'YYYY-MM-DD' : `Enter ${field.label.toLowerCase()}`}
                placeholderTextColor="#94A3B8"
                keyboardType={field.field_type === 'number' ? 'numeric' : 'default'}
                style={[
                  styles.input,
                  hasError && styles.inputError,
                ]}
              />
            )}

            {hasError && <Text style={styles.errorText}>{errors[field.key]}</Text>}
          </View>
        );
      })}

      <TouchableOpacity
        activeOpacity={0.9}
        disabled={isSubmitting}
        onPress={handleSubmit}
        style={[
          styles.submitBtn,
          { backgroundColor: isSubmitting ? '#94A3B8' : '#3B7FFF' },
        ]}
      >
        <Text style={styles.submitBtnText}>
          {isSubmitting ? 'Submitting...' : `Submit (${submit_action_ref})`}
        </Text>
      </TouchableOpacity>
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
    marginBottom: 12,
  },
  successAlert: {
    backgroundColor: '#DCFCE7',
    borderWidth: 1,
    borderColor: '#BBF7D0',
    borderRadius: 6,
    padding: 10,
    marginBottom: 12,
  },
  successText: {
    color: '#166534',
    fontSize: 12,
    fontWeight: '600',
  },
  formGroup: {
    marginBottom: 12,
  },
  label: {
    fontSize: 11,
    fontWeight: '600',
    color: '#475569',
    marginBottom: 4,
  },
  requiredStar: {
    color: '#EF4444',
  },
  input: {
    borderWidth: 1,
    borderColor: '#CBD5E1',
    borderRadius: 6,
    paddingVertical: 8,
    paddingHorizontal: 12,
    fontSize: 12,
    color: '#334155',
    backgroundColor: '#ffffff',
  },
  inputError: {
    borderColor: '#EF4444',
  },
  switchContainer: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingVertical: 4,
  },
  switchText: {
    fontSize: 12,
    color: '#334155',
  },
  selectGrid: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 6,
  },
  selectOptionBtn: {
    borderWidth: 1,
    borderColor: '#CBD5E1',
    borderRadius: 16,
    paddingVertical: 5,
    paddingHorizontal: 12,
    backgroundColor: '#F8FAFC',
  },
  selectOptionBtnSelected: {
    backgroundColor: '#3B7FFF',
    borderColor: '#3B7FFF',
  },
  selectOptionText: {
    fontSize: 10,
    color: '#475569',
  },
  selectOptionTextSelected: {
    color: '#ffffff',
    fontWeight: '600',
  },
  errorText: {
    fontSize: 10,
    color: '#EF4444',
    marginTop: 3,
    fontWeight: '500',
  },
  submitBtn: {
    borderRadius: 6,
    paddingVertical: 10,
    alignItems: 'center',
    marginTop: 10,
  },
  submitBtnText: {
    color: '#ffffff',
    fontSize: 12,
    fontWeight: '600',
  },
});
