---
name: burner-logging
description: Instrument services with wide events (canonical log lines): one structured, context-rich event per request per service. Use when writing or reviewing logging, designing observability for a service, or producing health and monitoring evidence in /burner work.
---

# Logging with wide events

## The rule

Emit **one event per request per service**, at completion, carrying everything known about that request. Do not scatter log lines through the handler.

## Every event carries

- **Request:** `request_id` (propagated across services), method, route, status code, outcome (`success` or `error`), `duration_ms`.
- **Business context:** the account, tier, cart value, feature flags evaluated: what lets you say "a premium customer could not pay $2,499", not just "checkout failed".
- **Environment:** service, version, commit, environment name, region and instance.
- **Errors:** type and message, on the same event.

High-cardinality fields (user IDs, request IDs) are the point; keep them.

## Structure

1. One logger, configured once at startup with the environment fields, used everywhere.
2. Middleware owns the event: it starts the timer, sets request and environment fields, and emits in a `finally` path so errors are logged too. Handlers only add business context.
3. JSON only, with the same field names in every service. Two levels: `info` and `error`.
4. Never log unstructured strings, secrets, tokens, request bodies or personal data that the retention policy does not cover.

## Anti-patterns

Several log lines per request; one logger per module; events without commit or version; technical fields without business context; free-text messages; different names for the same field across services.

## Evidence

Health and monitoring evidence (`health-report`, `monitoring-dashboards`, SLO records) is built from these events; correlate metrics, logs and traces on `request_id`. Burner's own control plane follows this rule.
