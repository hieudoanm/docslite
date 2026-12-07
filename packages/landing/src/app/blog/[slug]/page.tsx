import type { Metadata } from 'next';
import Link from 'next/link';
import { notFound } from 'next/navigation';
import type { FC } from 'react';
import { getPost, getPosts } from '@/lib/blog';

export const dynamicParams = false;

export const generateStaticParams = () =>
  getPosts().map((post) => ({ slug: post.slug }));

export const generateMetadata = async ({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> => {
  const { slug } = await params;
  const post = getPost(slug);
  if (!post) return {};
  return {
    title: post.title,
    description:
      post.description ||
      `Read ${post.title} on the docslite blog — documents in a file, queries in a binary.`,
    alternates: { canonical: `/blog/${post.slug}/` },
    openGraph: {
      type: 'article',
      title: post.title,
      description: post.description,
      publishedTime: post.date,
      authors: [post.author || 'hieudoan'],
      tags: post.tags,
    },
  };
};

const SITE_URL = 'https://hieudoanm.github.io/docslite';

const PostPage: FC<{ params: Promise<{ slug: string }> }> = async ({
  params,
}) => {
  const { slug } = await params;
  const post = getPost(slug);
  if (!post) notFound();

  const posts = getPosts();
  const index = posts.findIndex((p) => p.slug === slug);
  const previous = index > 0 ? posts[index - 1] : undefined;
  const next =
    index >= 0 && index < posts.length - 1 ? posts[index + 1] : undefined;

  const articleSchema = {
    '@context': 'https://schema.org',
    '@type': 'Article',
    headline: post.title,
    description: post.description,
    author: { '@type': 'Person', name: post.author || 'hieudoan' },
    datePublished: post.date,
    dateModified: post.date,
    publisher: { '@type': 'Organization', name: 'docslite' },
    mainEntityOfPage: {
      '@type': 'WebPage',
      '@id': `${SITE_URL}/blog/${post.slug}/`,
    },
    keywords: post.tags.join(', '),
  };

  const breadcrumbSchema = {
    '@context': 'https://schema.org',
    '@type': 'BreadcrumbList',
    itemListElement: [
      { '@type': 'ListItem', position: 1, name: 'Home', item: SITE_URL },
      {
        '@type': 'ListItem',
        position: 2,
        name: 'Blog',
        item: `${SITE_URL}/blog/`,
      },
      {
        '@type': 'ListItem',
        position: 3,
        name: post.title,
        item: `${SITE_URL}/blog/${post.slug}/`,
      },
    ],
  };

  return (
    <main>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(articleSchema) }}
      />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(breadcrumbSchema) }}
      />
      <section className="py-20">
        <div className="mx-auto w-full max-w-3xl px-5">
          <Link href="/blog/" className="text-primary text-sm no-underline">
            ← All posts
          </Link>
          <h1 className="text-base-content mt-4 mb-0 text-4xl leading-tight tracking-normal text-balance">
            {post.title}
          </h1>
          {post.description ? (
            <p className="text-base-content/60 mt-3 text-lg">
              {post.description}
            </p>
          ) : null}
          <div className="text-base-content/50 mt-4 flex flex-wrap items-center gap-x-3 gap-y-2 text-sm">
            {post.date ? <time dateTime={post.date}>{post.date}</time> : null}
            {post.author ? <span>{post.author}</span> : null}
            {post.tags.map((tag) => (
              <span
                key={tag}
                className="border-base-content/10 rounded-full border px-2.5 py-0.5 text-xs">
                {tag}
              </span>
            ))}
          </div>

          <article
            className="prose mt-8 max-w-none"
            dangerouslySetInnerHTML={{ __html: post.html }}
          />

          <nav className="border-base-content/10 mt-12 flex items-center justify-between gap-4 border-t pt-6">
            <div className="flex-1">
              {previous ? (
                <Link
                  href={`/blog/${previous.slug}/`}
                  className="border-base-content/10 group flex items-center gap-2 rounded-lg border px-4 py-2 text-sm no-underline">
                  <span aria-hidden="true">←</span>
                  <span className="flex flex-col">
                    <span className="text-base-content/50 text-xs">
                      Previous
                    </span>
                    <span className="font-medium">{previous.title}</span>
                  </span>
                </Link>
              ) : null}
            </div>
            <div className="flex-1 text-right">
              {next ? (
                <Link
                  href={`/blog/${next.slug}/`}
                  className="border-base-content/10 group ml-auto flex items-center justify-end gap-2 rounded-lg border px-4 py-2 text-sm no-underline">
                  <span className="flex flex-col items-end">
                    <span className="text-base-content/50 text-xs">Next</span>
                    <span className="font-medium">{next.title}</span>
                  </span>
                  <span aria-hidden="true">→</span>
                </Link>
              ) : null}
            </div>
          </nav>
        </div>
      </section>
    </main>
  );
};

export default PostPage;
