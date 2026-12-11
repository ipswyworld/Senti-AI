# core/validation/java_validation_service/Dockerfile
# Multi-stage build for the OWASP Java sanitization/validation service
# (Spring Boot, groupId ai.senti, artifactId validation-service).

# ---- Build stage ----
FROM maven:3.9-eclipse-temurin-17 AS build
WORKDIR /build

# Copy only the POM first so `mvn dependency:go-offline` is cached across
# rebuilds that only touch source files, not dependencies.
COPY pom.xml .
# Maven Central rate-limits shared CI addresses (HTTP 429), so retry the
# download with backoff instead of failing the build on the first refusal.
RUN for wait in 20 60 120 0; do \
      mvn -B -q dependency:go-offline && exit 0; \
      [ "$wait" -eq 0 ] && exit 1; \
      echo "dependency download failed; retrying in ${wait}s"; sleep "$wait"; \
    done

COPY src ./src
RUN mvn -B -q clean package -DskipTests

# ---- Runtime stage ----
FROM eclipse-temurin:17-jre-alpine AS runtime
WORKDIR /app

# openssl: needed by entrypoint.sh to build the PKCS12 keystore/truststore
# from the platform's PEM certs at container startup (see entrypoint.sh).
# keytool ships with the JRE image already.
RUN apk add --no-cache openssl

RUN addgroup -S senti && adduser -S senti -G senti
COPY --from=build /build/target/validation-service-1.0.0.jar /app/app.jar
COPY entrypoint.sh /app/entrypoint.sh
# /app/keystores is where entrypoint.sh writes the PKCS12 keystore/truststore
# it generates at startup — needs to be writable by the non-root `senti` user.
RUN mkdir -p /app/keystores \
    && chmod +x /app/entrypoint.sh \
    && chown -R senti:senti /app

USER senti
EXPOSE 8321
ENTRYPOINT ["/app/entrypoint.sh"]
