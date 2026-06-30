package ai.senti.validation.model;

public class SanitizeRequest {
    private String value;
    private String context;   // plain|html|kra_pin|mpesa_receipt|phone_ke|email|uuid|period|date

    public String getValue()   { return value; }
    public String getContext() { return context; }
    public void setValue(String v)   { this.value = v; }
    public void setContext(String c) { this.context = c; }
}
