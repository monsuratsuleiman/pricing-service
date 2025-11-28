import http from 'k6/http';
import { check } from 'k6';
import { Counter, Rate, Trend } from 'k6/metrics';
import { htmlReport } from 'https://raw.githubusercontent.com/benc-uk/k6-reporter/main/dist/bundle.js';
import { textSummary } from 'https://jslib.k6.io/k6-summary/0.0.1/index.js';

// Custom metrics
const requestDuration = new Trend('request_duration_custom');
const successRate = new Rate('success_rate');
const errorCount = new Counter('errors');

// Configuration from environment variables
const TARGET_URL = __ENV.TARGET_URL || 'http://localhost:8080';
const ITERATIONS = parseInt(__ENV.ITERATIONS) || 500000;
const VUS = parseInt(__ENV.VUS) || 100;

export const options = {
    scenarios: {
        load_test: {
            executor: 'shared-iterations',
            vus: VUS,
            iterations: ITERATIONS,
            maxDuration: '30m',
        },
    },
    thresholds: {
        http_req_duration: ['p(95)<500', 'p(99)<1000'],
        success_rate: ['rate>0.99'],
        errors: ['count<1000'],
    },
};

const payloads = [
    { product_id: 'PROD-001', quantity: 1, customer_tier: 'gold' },
    { product_id: 'PROD-002', quantity: 5, customer_tier: 'silver' },
    { product_id: 'PROD-003', quantity: 10, customer_tier: 'bronze' },
    { product_id: 'PROD-004', quantity: 2, customer_tier: null },
];

export default function () {
    // Randomly select a payload
    const payload = payloads[Math.floor(Math.random() * payloads.length)];

    const response = http.post(
        `${TARGET_URL}/execute`,
        JSON.stringify(payload),
        {
            headers: {
                'Content-Type': 'application/json',
            },
        }
    );

    // Record custom metrics
    requestDuration.add(response.timings.duration);

    const success = check(response, {
        'status is 200': (r) => r.status === 200,
        'response has price': (r) => {
            try {
                const body = JSON.parse(r.body);
                return body.price !== undefined;
            } catch {
                return false;
            }
        },
        'response has request_id': (r) => {
            try {
                const body = JSON.parse(r.body);
                return body.request_id !== undefined;
            } catch {
                return false;
            }
        },
    });

    if (success) {
        successRate.add(1);
    } else {
        successRate.add(0);
        errorCount.add(1);
    }
}

export function handleSummary(data) {
    // Generate unique timestamp for report filename
    const now = new Date();
    const timestamp = now.toISOString().replace(/[:.]/g, '-').slice(0, 19);

    // Calculate total duration
    const totalDurationMs = data.state.testRunDurationMs;
    const totalDurationSec = (totalDurationMs / 1000).toFixed(2);
    const totalIterations = data.metrics.iterations.values.count;
    const throughput = (totalIterations / (totalDurationMs / 1000)).toFixed(2);

    // Console summary with total duration
    console.log('\n========== LOAD TEST SUMMARY ==========');
    console.log(`Timestamp: ${now.toISOString()}`);
    console.log(`Total Iterations: ${totalIterations.toLocaleString()}`);
    console.log(`Total Duration: ${totalDurationSec}s`);
    console.log(`Throughput: ${throughput} req/s`);
    console.log(`VUs: ${VUS}`);
    console.log('========================================\n');

    return {
        [`/scripts/reports/report-${timestamp}.html`]: htmlReport(data),
        [`/scripts/reports/summary-${timestamp}.json`]: JSON.stringify(data, null, 2),
        'stdout': textSummary(data, { indent: ' ', enableColors: true }),
    };
}
