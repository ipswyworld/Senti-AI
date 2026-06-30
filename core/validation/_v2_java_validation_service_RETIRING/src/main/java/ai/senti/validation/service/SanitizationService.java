package ai.senti.validation.service;

import ai.senti.validation.model.SanitizeRequest;
import ai.senti.validation.model.SanitizeResponse;
import org.owasp.html.HtmlPolicyBuilder;
import org.owasp.html.PolicyFactory;
import org.springframework.stereotype.Service;

import java.util.*;
import java.util.regex.Pattern;

@Service
public class SanitizationService {

    // OWASP Java HTML Sanitizer - zero-HTML policy for all financial fields
    private static final PolicyFactory NO_HTML_POLICY =
        new HtmlPolicyBuilder().toFactory();

    // Allow only basic formatting in narrative/notes fields
    private static final PolicyFactory SAFE_HTML_POLICY =
        new HtmlPolicyBuilder()
            .allowElements("b", "i", "u", "p", "br", "ul", "ol", "li")
            .toFactory();

    // Kenya-specific patterns
    private static final Pattern KRA_PIN_PATTERN = Pattern.compile("^[AP]\\d{9}[A-Z]$");
    private static final Pattern MPESA_RECEIPT   = Pattern.compile("^[A-Z0-9]{10,12}$");
    private static final Pattern PHONE_KE        = Pattern.compile("^(\\+254|254|0)7\\d{8}$");
    private static final Pattern EMAIL_PATTERN   = Pattern.compile("^[a-zA-Z0-9._%+\\-]+@[a-zA-Z0-9.\\-]+\\.[a-zA-Z]{2,}$");
    private static final Pattern UUID_PATTERN    = Pattern.compile("^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$");
    private static final Pattern PERIOD_PATTERN  = Pattern.compile("^\\d{4}-\\d{2}$");
    private static final Pattern DATE_PATTERN    = Pattern.compile("^\\d{4}-\\d{2}-\\d{2}$");

    // SQL injection patterns (defense in depth - Rust already checks these)
    private static final List<Pattern> SQL_PATTERNS = List.of(
        Pattern.compile("(?i)(union\\s+select|insert\\s+into|drop\\s+table|delete\\s+from|update\\s+set|exec\\s*\\(|xp_cmdshell|information_schema|pg_sleep|waitfor\\s+delay)"),
        Pattern.compile("(?i)(or\\s+1\\s*=\\s*1|and\\s+1\\s*=\\s*1|or\\s+'[^']+'\\s*=\\s*'[^']+')"),
        Pattern.compile("--\\s*$", Pattern.MULTILINE)
    );

    public SanitizeResponse sanitize(SanitizeRequest request) {
        String input    = request.getValue();
        String context  = request.getContext() != null ? request.getContext() : "plain";

        if (input == null || input.isEmpty()) {
            return SanitizeResponse.clean("", context);
        }

        // 1. Strip null bytes
        input = input.replace("\0", "");

        // 2. SQL injection scan
        for (Pattern p : SQL_PATTERNS) {
            if (p.matcher(input).find()) {
                return SanitizeResponse.violation(input, "sql_injection", context);
            }
        }

        // 3. Context-specific validation
        String sanitized;
        switch (context) {
            case "kra_pin":
                if (!KRA_PIN_PATTERN.matcher(input.trim()).matches()) {
                    return SanitizeResponse.violation(input, "invalid_kra_pin", context);
                }
                sanitized = input.trim().toUpperCase();
                break;

            case "mpesa_receipt":
                if (!MPESA_RECEIPT.matcher(input.trim()).matches()) {
                    return SanitizeResponse.violation(input, "invalid_mpesa_receipt", context);
                }
                sanitized = input.trim().toUpperCase();
                break;

            case "phone_ke":
                String normalized = normalizeKenyaPhone(input.trim());
                if (normalized == null) {
                    return SanitizeResponse.violation(input, "invalid_kenya_phone", context);
                }
                sanitized = normalized;
                break;

            case "email":
                if (!EMAIL_PATTERN.matcher(input.trim().toLowerCase()).matches()) {
                    return SanitizeResponse.violation(input, "invalid_email", context);
                }
                sanitized = input.trim().toLowerCase();
                break;

            case "uuid":
                if (!UUID_PATTERN.matcher(input.trim().toLowerCase()).matches()) {
                    return SanitizeResponse.violation(input, "invalid_uuid", context);
                }
                sanitized = input.trim().toLowerCase();
                break;

            case "period":
                if (!PERIOD_PATTERN.matcher(input.trim()).matches()) {
                    return SanitizeResponse.violation(input, "invalid_period", context);
                }
                sanitized = input.trim();
                break;

            case "date":
                if (!DATE_PATTERN.matcher(input.trim()).matches()) {
                    return SanitizeResponse.violation(input, "invalid_date", context);
                }
                sanitized = input.trim();
                break;

            case "html":
                sanitized = SAFE_HTML_POLICY.sanitize(input);
                break;

            default:
                // Plain text - strip all HTML
                sanitized = NO_HTML_POLICY.sanitize(input);
                // Additional: strip Unicode control characters
                sanitized = sanitized.replaceAll("[\\p{Cntrl}&&[^\r\n\t]]", "");
                // Truncate to max safe length
                if (sanitized.length() > 32768) {
                    sanitized = sanitized.substring(0, 32768);
                }
                break;
        }

        return SanitizeResponse.clean(sanitized, context);
    }

    public Map<String, SanitizeResponse> sanitizeBatch(Map<String, SanitizeRequest> fields) {
        Map<String, SanitizeResponse> results = new LinkedHashMap<>();
        for (Map.Entry<String, SanitizeRequest> entry : fields.entrySet()) {
            results.put(entry.getKey(), sanitize(entry.getValue()));
        }
        return results;
    }

    private String normalizeKenyaPhone(String phone) {
        String cleaned = phone.replaceAll("[\\s\\-]", "");
        if (cleaned.startsWith("+254") && cleaned.length() == 13) return cleaned;
        if (cleaned.startsWith("254")  && cleaned.length() == 12) return "+" + cleaned;
        if (cleaned.startsWith("0")    && cleaned.length() == 10) return "+254" + cleaned.substring(1);
        if (PHONE_KE.matcher(cleaned).matches()) return cleaned;
        return null;
    }
}
