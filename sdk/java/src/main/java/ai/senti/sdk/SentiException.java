package ai.senti.sdk;

/**
 * Thrown when the Senti API returns an error response.
 */
public class SentiException extends RuntimeException {

    private final int statusCode;
    private final String code;

    public SentiException(int statusCode, String code, String message) {
        super(message);
        this.statusCode = statusCode;
        this.code = code;
    }

    public int getStatusCode() {
        return statusCode;
    }

    public String getCode() {
        return code;
    }
}
