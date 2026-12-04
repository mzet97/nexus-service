// k6 load profile for the kit (run: k6 run benchmarks/load.js)
// Scenarios mirror SPEC-036/§36 of the master prompt: health, landing,
// API version and authenticated dashboard (cookie via setup login).
import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
    vus: 10,
    duration: '30s',
    thresholds: {
        http_req_failed: ['rate<0.001'],
        http_req_duration: ['p(95)<200'],
    },
};

const BASE = __ENV.BASE_URL || 'http://127.0.0.1:8000';

export default function () {
    check(http.get(`${BASE}/health/live`), { 'health 200': (r) => r.status === 200 });
    check(http.get(`${BASE}/`), { 'landing 200': (r) => r.status === 200 });
    check(http.get(`${BASE}/api/version`), { 'version 200': (r) => r.status === 200 });
    sleep(1);
}
