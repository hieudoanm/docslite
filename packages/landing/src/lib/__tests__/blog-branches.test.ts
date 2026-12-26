import { describe, expect, it, vi } from 'vitest';

// Synthetic filesystem exercising blog.ts edge branches: nested dirs,
// missing/malformed frontmatter, tag arrays, order/date sorting fallbacks,
// slug-derived titles.

vi.mock('node:fs', async () => {
  const dirent = (name: string, dir: boolean) => ({
    name,
    isDirectory: () => dir,
    isFile: () => !dir,
  });
  const files: Record<string, string> = {
    '/mock/md/blog/plain.md': 'plain body, no frontmatter at all\n',
    '/mock/md/blog/nested/deep.md':
      '---\ntitle: "Quoted Title"\ntags: "[Alpha, beta, ALPHA]"\norder: 2\n---\n# Deep\n\nbody\n',
    '/mock/md/blog/fallback-title.md':
      '---\norder: 1\ntags: single\nauthor: A\ndate: 2024-01-01\n---\nno heading here\n',
    '/mock/md/blog/broken.md': '---\nunterminated frontmatter\n',
    '/mock/md/blog/badorder.md': '---\norder: notanumber\n# H\n---\nbody\n',
    '/mock/md/blog/dated.md':
      '---\ndate: 2024-02-02\ntags: "x, y ,, z"\n---\n# Dated Post\n\nbody\n',
    '/mock/md/blog/skip.txt': 'not a post',
  };
  const dirs: Record<string, ReturnType<typeof dirent>[]> = {
    '/mock/md/blog': [
      dirent('plain.md', false),
      dirent('nested', true),
      dirent('fallback-title.md', false),
      dirent('broken.md', false),
      dirent('badorder.md', false),
      dirent('dated.md', false),
      dirent('skip.txt', false),
    ],
    '/mock/md/blog/nested': [dirent('deep.md', false)],
  };
  return {
    existsSync: (p: string) => p in dirs || p in files,
    readdirSync: (dir: string, opts?: { withFileTypes?: boolean }) => {
      const entries = dirs[dir] ?? [];
      return opts?.withFileTypes ? entries : entries.map((e) => e.name);
    },
    readFileSync: (p: string) => {
      if (!(p in files)) throw new Error(`ENOENT ${p}`);
      return files[p];
    },
  };
});

describe('blog edge branches', () => {
  it('parses synthetic posts exercising fallbacks and recursion', async () => {
    vi.resetModules();
    vi.doMock('node:path', async () => {
      const actual =
        await vi.importActual<typeof import('node:path')>('node:path');
      return {
        ...actual,
        join: (...parts: string[]) => parts.join('/').replace(/\/+/g, '/'),
        basename: (p: string) => p.split('/').pop() ?? '',
      };
    });
    vi.spyOn(process, 'cwd').mockReturnValue('/mock');
    const mod = await import('../blog');
    const posts = mod.getPosts();
    const bySlug = Object.fromEntries(posts.map((p) => [p.slug, p]));

    // recursion into nested/
    expect(bySlug['deep']).toBeDefined();
    expect(bySlug['deep'].tags).toEqual(['alpha', 'beta']);
    // quoted title parsed
    expect(bySlug['deep'].title).toBe('Quoted Title');
    // slug-derived title fallback when no frontmatter title nor heading
    expect(bySlug['fallback-title'].title).toBe('Fallback Title');
    // single non-array tag
    expect(bySlug['fallback-title'].tags).toEqual(['single']);
    // broken frontmatter yields body as-is
    expect(bySlug['broken']).toBeDefined();
    // NaN order dropped
    expect(bySlug['badorder'].order).toBeUndefined();
    // non-md files skipped
    expect(bySlug['skip']).toBeUndefined();
    // ordering: order-bearing posts first, then dated
    expect(posts[0].slug).toBe('fallback-title');
  });

  it('returns empty when posts dir missing', async () => {
    vi.resetModules();
    vi.spyOn(process, 'cwd').mockReturnValue('/nonexistent');
    const mod = await import('../blog');
    expect(mod.getPosts()).toEqual([]);
  });
});
