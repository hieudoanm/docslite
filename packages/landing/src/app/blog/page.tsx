import type { Metadata } from 'next';
import Link from 'next/link';
import type { FC } from 'react';
import { getPosts } from '@/lib/blog';

export const metadata: Metadata = {
  title: 'Blog',
  description:
    'Tutorials and essays on docslite — the embedded document database in a single file: CLI, studio UI, WASM SDK, and real projects built on it.',
  alternates: { canonical: '/blog/' },
};

const SITE_URL = 'https://hieudoanm.github.io/docslite';

const BlogPage: FC = () => {
  const posts = getPosts();

  const blogSchema = {
    '@context': 'https://schema.org',
    '@type': 'Blog',
    name: 'docslite Blog',
    description:
      'Tutorials and essays on docslite — documents in a file, queries in a binary.',
    url: `${SITE_URL}/blog/`,
    blogPost: posts.slice(0, 10).map((post) => ({
      '@type': 'BlogPosting',
      headline: post.title,
      description: post.description,
      url: `${SITE_URL}/blog/${post.slug}/`,
      datePublished: post.date,
      author: { '@type': 'Person', name: post.author || 'hieudoan' },
    })),
  };

  return (
    <main>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(blogSchema) }}
      />
      <section className="py-20">
        <div className="mx-auto w-full max-w-3xl px-5">
          <h1 className="m-0 text-4xl leading-tight tracking-normal text-balance">
            Blog
          </h1>
          <p className="text-base-content/60 mt-3 text-lg">
            Tutorials and essays on docslite — the embedded document database
            that lives in a single file.
          </p>
          <p className="text-base-content/50 mt-2 text-sm">
            {posts.length} {posts.length === 1 ? 'post' : 'posts'}
          </p>

          <div className="mt-10 space-y-6">
            {posts.map((post) => (
              <article
                key={post.slug}
                className="card border-base-300 bg-base-100 border p-6">
                <h2 className="text-base-content m-0 text-xl leading-tight">
                  <Link
                    href={`/blog/${post.slug}/`}
                    className="hover:text-primary no-underline">
                    {post.title}
                  </Link>
                </h2>
                {post.description ? (
                  <p className="text-base-content/60 mt-2 text-sm">
                    {post.description}
                  </p>
                ) : null}
                <div className="text-base-content/50 mt-3 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
                  {post.date ? (
                    <time dateTime={post.date}>{post.date}</time>
                  ) : null}
                  {post.author ? <span>{post.author}</span> : null}
                  {post.tags.map((tag) => (
                    <span
                      key={tag}
                      className="border-base-content/10 rounded-full border px-2 py-0.5">
                      {tag}
                    </span>
                  ))}
                </div>
              </article>
            ))}
          </div>
        </div>
      </section>
    </main>
  );
};

export default BlogPage;
