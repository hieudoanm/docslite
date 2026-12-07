import { marked } from 'marked';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { addHeadingIds, frameSvgs, toPlainText } from './docs';

const POSTS_DIR = path.join(process.cwd(), 'md', 'blog');
const POST_FILE = /^[a-z0-9-]+\.md$/i;
// Must match basePath in next.config.ts (GitHub Pages project site).
// Used in raw HTML hrefs, so basePath is not applied automatically.
const BASE_PATH = process.env.NODE_ENV === 'production' ? '/docslite' : '';

export interface BlogPost {
  /** URL slug — the filename without .md */
  slug: string;
  title: string;
  description?: string;
  author?: string;
  date?: string;
  order?: number;
  tags: string[];
  /** Rendered HTML (marked + heading ids + framed SVGs) */
  html: string;
  /** Plain text for the search index */
  text: string;
}

const parseFrontmatter = (
  raw: string
): { data: Record<string, string>; body: string } => {
  if (!raw.startsWith('---')) return { data: {}, body: raw };
  const parts = raw.split('---');
  if (parts.length < 3) return { data: {}, body: raw };
  const data: Record<string, string> = {};
  for (const line of parts[1].split('\n')) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith('#')) continue;
    const idx = trimmed.indexOf(':');
    if (idx === -1) continue;
    const key = trimmed.slice(0, idx).trim();
    const value = trimmed
      .slice(idx + 1)
      .trim()
      .replace(/^['"]|['"]$/g, '');
    data[key] = value;
  }
  return { data, body: parts.slice(2).join('---').replace(/^\n+/, '') };
};

const parseTags = (value: string | undefined): string[] => {
  if (!value) return [];
  const trimmed = value.trim();
  const list =
    trimmed.startsWith('[') && trimmed.endsWith(']')
      ? trimmed.slice(1, -1).split(',')
      : trimmed.split(',');
  return Array.from(
    new Set(
      list
        .map((tag) => tag.trim().replace(/^['"]|['"]$/g, ''))
        .filter(Boolean)
        .map((tag) => tag.toLowerCase())
    )
  );
};

const titleFor = (data: Record<string, string>, body: string, slug: string) => {
  const heading = body.match(/^#\s+(.+)$/m)?.[1]?.trim();
  return (
    data.title?.trim() ||
    heading ||
    slug
      .split('-')
      .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
      .join(' ')
  );
};

/** Prefix site-absolute hrefs (`/docs/…`, `/blog/…`) with the basePath. */
const rewriteInternalLinks = (html: string): string => {
  if (!BASE_PATH) return html;
  return html.replace(/href="\/(?!\/)/g, `href="${BASE_PATH}/`);
};

const renderPost = (filePath: string): BlogPost => {
  const slug = path.basename(filePath).replace(/\.md$/i, '');
  const raw = readFileSync(filePath, 'utf8');
  const { data, body } = parseFrontmatter(raw);
  const order = data.order !== undefined ? Number(data.order) : undefined;
  const html = rewriteInternalLinks(
    addHeadingIds(frameSvgs(marked.parse(body, { async: false }) as string))
  );
  return {
    slug,
    title: titleFor(data, body, slug),
    description: data.description,
    author: data.author,
    date: data.date,
    order: Number.isNaN(order as number) ? undefined : order,
    tags: parseTags(data.tags),
    html,
    text: toPlainText(html),
  };
};

const collectPostFiles = (dir: string): string[] => {
  const files: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...collectPostFiles(full));
    } else if (entry.isFile() && POST_FILE.test(entry.name)) {
      files.push(full);
    }
  }
  return files;
};

export const getPosts = (): BlogPost[] => {
  if (!existsSync(POSTS_DIR)) return [];
  return collectPostFiles(POSTS_DIR)
    .map(renderPost)
    .sort((left, right) => {
      if (left.order !== undefined && right.order !== undefined) {
        return left.order - right.order;
      }
      if (left.order !== undefined) return -1;
      if (right.order !== undefined) return 1;
      if (left.date && right.date) return left.date.localeCompare(right.date);
      return left.title.localeCompare(right.title, undefined, {
        numeric: true,
      });
    });
};

export const getPost = (slug: string): BlogPost | undefined => {
  if (!/^[a-z0-9-]+$/.test(slug)) return undefined;
  return getPosts().find((post) => post.slug === slug);
};
