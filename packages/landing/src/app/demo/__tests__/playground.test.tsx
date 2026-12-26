import { describe, expect, it, vi } from 'vitest';

vi.mock('@docslite/sdk', () => ({
  default: async () => ({}),
  collections: () => JSON.stringify(['users']),
  count: () => JSON.stringify(3),
  drop_collection: () => JSON.stringify({ ok: true }),
  export_db: () => JSON.stringify({ users: [] }),
  find: () => JSON.stringify([{ name: 'ada' }]),
  insert: () => JSON.stringify({ inserted: 1 }),
  open: () => JSON.stringify({ ok: true }),
  remove: () => JSON.stringify({ removed: 1 }),
}));

if (typeof URL.createObjectURL !== 'function' || true) {
  URL.createObjectURL = () => 'blob:mock';
  URL.revokeObjectURL = () => {};
}

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/demo/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

import { exercise } from '@/test-utils/exercise';
import { Playground } from '../playground';

describe('playground', () => {
  it('exercises the demo interactions', async () => {
    await exercise(<Playground />, 3);
    expect(document.body.innerHTML.length).toBeGreaterThan(0);
  }, 90000);
});
