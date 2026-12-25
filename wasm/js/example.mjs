import { readFileSync } from 'node:fs';
import { load, QuadError } from './quad.js';

const quad = await load(readFileSync(process.argv[2]));
const f = x => 1 / (1 + x * x);

const finite = quad.f64.qags(f, 0, 1);
console.log('qags:', finite.value.toPrecision(12),
  'error', finite.abserr.toPrecision(3), 'evaluations', finite.evaluations, finite.status);
const infinite = quad.f64.qagi(f, 0, Infinity);
console.log('qagi:', infinite.value.toPrecision(12),
  'error', infinite.abserr.toPrecision(3), 'evaluations', infinite.evaluations, infinite.status);
const single = quad.f32.tanhSinh(f, 0, 1);
console.log('tanhSinh_f32:', single.value.toPrecision(5),
  'error', single.abserr.toPrecision(3), 'evaluations', single.evaluations, single.status);
console.log('simpson:', quad.f64.simpson([1, 4, 9, 16, 25], 1).toPrecision(12));
const area = quad.f64.trapezoidXU([0, 1, 3], [1, 2, 4], [0.1, 0.1, 0.1]);
console.log('trapezoidXU:', area.value, area.uncertainty.toPrecision(6));
console.log('cumulativeTrapezoidX:', Array.from(quad.f64.cumulativeTrapezoidX([0, 1, 3], [1, 2, 4])).join(' '));

try {
  quad.f64.qags(f, 0, 1, { limit: 51 });
} catch (error) {
  if (!(error instanceof QuadError)) throw error;
  console.log('error:', error.code, error.codeName + ':', error.reason);
}
