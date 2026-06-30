# docs/security/MASVS_AUDIT.md
# OWASP MASVS Audit — Senti AI Mobile Apps
## Apps: SentiAI Mobile (teal) + SentiBusiness Mobile (violet)
## MASVS Version: 2.0.0 | Date: 2025-12-26

### MASVS-STORAGE — Data Storage and Privacy

| ID | Control | SentiAI | SentiBiz | Status | Implementation |
|----|---------|---------|---------|--------|----------------|
| MASVS-STORAGE-1 | No sensitive data in app logs | PASS | PASS | Done | Log masking in React Native Logger |
| MASVS-STORAGE-2 | No sensitive data in backups | PASS | PASS | Done | `android:allowBackup="false"`, iOS excludes sensitive keys from backup |
| MASVS-STORAGE-3 | Sensitive data not in screenshots | PASS | PASS | Done | FLAG_SECURE on Android, prevent screenshot in Swift |
| MASVS-STORAGE-4 | No sensitive data in keyboard cache | PASS | PASS | Done | `autoCompleteType="off"` on financial inputs |
| MASVS-STORAGE-5 | No sensitive data in clipboard | WARN | WARN | Partial | Account numbers should clear clipboard after 30s |
| MASVS-STORAGE-6 | Sensitive data not exposed via IPC | PASS | PASS | Done | Content providers locked, no exported activities exposing data |
| MASVS-STORAGE-7 | No auth credentials in client storage | PASS | PASS | Done | JWT in SecureStorage (Keychain iOS, Keystore Android), never AsyncStorage |
| MASVS-STORAGE-8 | No sensitive data in binary/cache | PASS | PASS | Done | Response caching disabled for auth endpoints |

### MASVS-CRYPTO — Cryptography

| ID | Control | Status | Implementation |
|----|---------|--------|----------------|
| MASVS-CRYPTO-1 | Use cryptography according to current best practices | PASS | AES-256-GCM for local encryption, RSA-2048 for key exchange |
| MASVS-CRYPTO-2 | Random values from secure random number generator | PASS | `crypto.getRandomValues()` — never Math.random() for security |
| MASVS-CRYPTO-3 | App not rely on deprecated crypto algorithms | PASS | No MD5/SHA1 for security; TLS 1.2+ only |

### MASVS-AUTH — Authentication and Authorization

| ID | Control | Status | Implementation |
|----|---------|--------|----------------|
| MASVS-AUTH-1 | Remote endpoint requires auth for all sensitive functionality | PASS | All financial endpoints require JWT, FEE engine enforces at Rust layer |
| MASVS-AUTH-2 | Biometric auth used as primary or secondary factor | PASS | Face ID/Touch ID as MFA on mobile via `react-native-biometrics` |
| MASVS-AUTH-3 | Stateless session tokens signed and verified | PASS | RS256 JWT, 1-hour access token, 30-day refresh |
| MASVS-AUTH-4 | Re-authentication required for sensitive actions | WARN | Step-up auth configured in Rust — mobile needs to trigger on payroll/payments |

### MASVS-NETWORK — Network Communication

| ID | Control | Status | Implementation |
|----|---------|--------|----------------|
| MASVS-NETWORK-1 | Data encrypted in transit using TLS | PASS | TLS 1.3 for all API calls; cleartext disabled in network config |
| MASVS-NETWORK-2 | Certificate pinning implemented | WARN | Pin SHA-256 of leaf + intermediate for api.senti.ai — `react-native-ssl-pinning` |
| MASVS-NETWORK-3 | App only communicates with intended endpoints | PASS | API_URL from env; no hardcoded IPs |

### MASVS-PLATFORM — Platform Interaction

| ID | Control | Status | Implementation |
|----|---------|--------|----------------|
| MASVS-PLATFORM-1 | Minimal permissions requested | PASS | Camera (doc scan), Contacts (payee lookup) only — no location/microphone |
| MASVS-PLATFORM-2 | WebViews do not evaluate untrusted content | PASS | WebViews disabled except for OAuth flows; `javaScriptEnabled=false` default |
| MASVS-PLATFORM-3 | Deep links validated before processing | WARN | Add origin validation for senti:// deep links |
| MASVS-PLATFORM-4 | Exported components do not expose sensitive functionality | PASS | No exported Activities/Services expose financial data |

### MASVS-CODE — Code Quality

| ID | Control | Status | Implementation |
|----|---------|--------|----------------|
| MASVS-CODE-1 | App signed with valid certificate | PASS | Production keystore managed in CI secrets; not stored in repo |
| MASVS-CODE-2 | App built in release mode with ProGuard | PASS | Android: R8 obfuscation. iOS: bitcode enabled |
| MASVS-CODE-3 | No unnecessary permissions in manifest | PASS | Manifest audited — only camera, contacts, biometric |
| MASVS-CODE-4 | Free of obvious vulnerabilities | PASS | No eval(), no innerHTML, no dangerouslySetInnerHTML |

### Remediation Items

**HIGH — Clipboard clearing (MASVS-STORAGE-5):**
```typescript
// Add to all account number / card number displays
import Clipboard from '@react-native-clipboard/clipboard';

const copyWithTimeout = (value: string) => {
  Clipboard.setString(value);
  setTimeout(() => Clipboard.setString(''), 30_000); // Clear after 30s
};
```

**HIGH — Certificate pinning (MASVS-NETWORK-2):**
```typescript
// react-native-ssl-pinning configuration
import { fetch } from 'react-native-ssl-pinning';

const pinnedFetch = (url: string, options: any) =>
  fetch(url, {
    ...options,
    sslPinning: {
      certs: ['api.senti.ai_leaf', 'senti_intermediate_ca'],
    },
  });
```

**MEDIUM — Deep link validation (MASVS-PLATFORM-3):**
```typescript
// App.tsx — validate all incoming deep links
Linking.addEventListener('url', ({ url }) => {
  const parsed = new URL(url);
  const ALLOWED_SCHEMES  = ['senti', 'https'];
  const ALLOWED_HOSTS    = ['senti.ai', 'pay.senti.ai', 'app.senti.ai'];

  if (!ALLOWED_SCHEMES.includes(parsed.protocol.replace(':','')) ||
      !ALLOWED_HOSTS.includes(parsed.hostname)) {
    console.warn('Rejected invalid deep link:', url);
    return;
  }
  // Process safe deep link
});
```

**MEDIUM — Step-up auth on mobile (MASVS-AUTH-4):**
```typescript
// Trigger step-up before payroll or payment actions
const requireStepUp = async () => {
  const result = await LocalAuthentication.authenticateAsync({
    promptMessage: 'Confirm your identity to proceed',
    cancelLabel:   'Cancel',
  });
  if (!result.success) throw new Error('Authentication required');
};
```
