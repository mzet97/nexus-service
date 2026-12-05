# SPEC-017 — Installable Technician PWA (Safe Static Shell)

**Status:** VERIFIED (R3 — Field Operations, closes `FIND-008`)
**Depends on:** `SPEC-008` (Field Service), `SPEC-034` (Product UX Redesign)

## 1. Objective

Turn `/field` (Surface C) into a real, installable Progressive Web App without faking offline synchronization:

- Valid Web App Manifest (`/manifest.webmanifest`) served with `application/manifest+json`.
- Real PNG icons (`192×192` and `512×512`) under `/icons/`.
- Real Service Worker (`/sw.js`) registered cleanly in the browser and served with `Cache-Control: no-cache`.
- Strict security boundary: `/sw.js` caches **ONLY** public static assets (`/manifest.webmanifest`, `/icons/*`, `/build/assets/*`) and **NEVER** caches HTML pages, Inertia JSON payloads, `/portal/*`, `/api/*`, or any authenticated response.
- Honest UI copy stating clearly: PWA installable for fast field access; offline mutation queue belongs to `SPEC-018` (R5).

## 2. Requirements

- **FR-017-01:** `public/manifest.webmanifest` defines `name`, `short_name`, `start_url: "/field"`, `scope: "/"`, `display: "standalone"`, `theme_color`, `background_color`, and `icons` pointing to valid `192×192` and `512×512` PNG files.
- **FR-017-02:** `resources/views/app.html` links `<link rel="manifest" href="/manifest.webmanifest">`, `<meta name="theme-color" content="#0B0B1A">`, and `<link rel="apple-touch-icon" href="/icons/icon-192.png">`.
- **FR-017-03:** `resources/js/app.tsx` registers `/sw.js` on load when `'serviceWorker' in navigator` (gracefully skipping non-browser/SSR contexts).
- **SEC-017-01 (No Authenticated Caching):** `public/sw.js` explicitly inspects `request.method === 'GET'`, same-origin URL, and allowlisted static prefixes (`/build/assets/`, `/icons/`, `/manifest.webmanifest`). All other requests (navigation HTML, `X-Inertia` requests, POST/DELETE, `/api/*`, `/portal/*`, `/work-orders/*/evidences/*`) pass directly to the network without ever entering `caches`.
- **SEC-017-02 (CSP Compatibility):** `security_headers` middleware allows `worker-src 'self'` and `manifest-src 'self'` while keeping strict `script-src 'self'`.

## 3. Acceptance Criteria (Given/When/Then)

- **AC-017-01:** Given an HTTP `GET /manifest.webmanifest`, then status is `200`, `Content-Type` contains `application/manifest+json`, and JSON includes `start_url: "/field"` and `192x192` + `512x512` icons.
- **AC-017-02:** Given HTTP `GET /icons/icon-192.png` and `GET /icons/icon-512.png`, then both return `200` with PNG magic bytes (`\x89PNG`).
- **AC-017-03:** Given HTTP `GET /sw.js`, then status is `200`, `Content-Type` is JavaScript, `Cache-Control` includes `no-cache`, and the script only caches static allowlisted assets.
