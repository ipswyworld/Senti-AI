package ai.senti.validation.controller;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.Map;

/**
 * Minimal liveness endpoint. docker-compose's healthcheck (and anything else
 * probing this service) needs something to actually hit — before this class
 * existed, /health didn't exist anywhere in the app and every healthcheck
 * attempt would 404 regardless of whether the container itself was fine.
 */
@RestController
public class HealthController {

    @GetMapping("/health")
    public Map<String, String> health() {
        return Map.of("status", "ok", "service", "senti-validation-service");
    }
}
