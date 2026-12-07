import type { MetadataRoute } from 'next';
import { describe, expect, it } from 'vitest';
import sitemap from '../sitemap';

describe('sitemap', () => {
  it('returns the site root and every page', () => {
    const entries: MetadataRoute.Sitemap = sitemap();
    const urls = entries.map((e) => e.url);
    expect(urls[0]).toBe('https://hieudoanm.github.io/docslite/');
    expect(urls).toContain('https://hieudoanm.github.io/docslite/downloads/');
    expect(new Set(urls).size).toBe(urls.length);
  });
});
