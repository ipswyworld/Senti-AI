package ai.senti.validation.controller;

import ai.senti.validation.model.SanitizeRequest;
import ai.senti.validation.model.SanitizeResponse;
import ai.senti.validation.service.SanitizationService;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.Map;

@RestController
@RequestMapping("/api/v1/validation")
public class SanitizationController {

    private final SanitizationService sanitizationService;

    @Autowired
    public SanitizationController(SanitizationService sanitizationService) {
        this.sanitizationService = sanitizationService;
    }

    @PostMapping("/sanitize")
    public ResponseEntity<SanitizeResponse> sanitize(@RequestBody SanitizeRequest request) {
        SanitizeResponse response = sanitizationService.sanitize(request);
        return ResponseEntity.ok(response);
    }

    @PostMapping("/sanitize/batch")
    public ResponseEntity<Map<String, SanitizeResponse>> sanitizeBatch(@RequestBody Map<String, SanitizeRequest> fields) {
        Map<String, SanitizeResponse> responses = sanitizationService.sanitizeBatch(fields);
        return ResponseEntity.ok(responses);
    }
}
