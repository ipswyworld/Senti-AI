package ai.senti.validation.model;

public class SanitizeResponse {
    private boolean clean;
    private String  sanitized;
    private String  violation;
    private String  context;

    public static SanitizeResponse clean(String sanitized, String context) {
        SanitizeResponse r = new SanitizeResponse();
        r.clean     = true;
        r.sanitized = sanitized;
        r.context   = context;
        return r;
    }

    public static SanitizeResponse violation(String original, String violationType, String context) {
        SanitizeResponse r = new SanitizeResponse();
        r.clean     = false;
        r.sanitized = null;
        r.violation = violationType;
        r.context   = context;
        return r;
    }

    public boolean isClean()    { return clean; }
    public String getSanitized(){ return sanitized; }
    public String getViolation(){ return violation; }
    public String getContext()  { return context; }
}
