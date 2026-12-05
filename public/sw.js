/* Nexus Service — Safe Static-Only Service Worker (SPEC-017 / FIND-008)
 *
 * SECURITY INVARIANT:
 * - Caches ONLY public, unauthenticated static shell assets
 *   (/manifest.webmanifest, /icons/*, /build/assets/*).
 * - NEVER caches HTML documents, Inertia JSON responses, /api/*, /portal/*,
 *   private work-order evidences, or any authenticated response.
 */

const CACHE_NAME = 'nexus-static-v1';
const STATIC_PRECACHE = ['/manifest.webmanifest', '/icons/icon-192.png', '/icons/icon-512.png'];

function isSafeStaticRequest(request) {
    if (request.method !== 'GET') return false;
    if (request.headers.get('X-Inertia')) return false;
    const url = new URL(request.url);
    if (url.origin !== self.location.origin) return false;
    return (
        url.pathname === '/manifest.webmanifest' ||
        url.pathname.startsWith('/icons/') ||
        url.pathname.startsWith('/build/assets/')
    );
}

self.addEventListener('install', (event) => {
    event.waitUntil(
        caches
            .open(CACHE_NAME)
            .then((cache) => cache.addAll(STATIC_PRECACHE))
            .then(() => self.skipWaiting()),
    );
});

self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((keys) => Promise.all(keys.filter((key) => key !== CACHE_NAME).map((key) => caches.delete(key))))
            .then(() => self.clients.claim()),
    );
});

self.addEventListener('fetch', (event) => {
    if (!isSafeStaticRequest(event.request)) {
        return;
    }

    event.respondWith(
        caches.match(event.request).then((cached) => {
            if (cached) return cached;
            return fetch(event.request).then((response) => {
                if (response && response.ok && response.type === 'basic') {
                    const copy = response.clone();
                    caches.open(CACHE_NAME).then((cache) => cache.put(event.request, copy));
                }
                return response;
            });
        }),
    );
});
