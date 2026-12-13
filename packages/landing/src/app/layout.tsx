import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import Footer from '@/components/molecules/Footer';
import Navbar from '@/components/molecules/Navbar';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('docslite-theme');if(!t){t='docslite-light';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });

const GITHUB = 'https://github.com/hieudoanm/docslite';
const BASE = process.env.NODE_ENV === 'production' ? '/docslite' : '';
const LOGO =
  process.env.NODE_ENV === 'production' ? '/docslite/logo.svg' : '/favicon.svg';

const NAV_LINKS = [
  { label: 'Demo', href: '/demo/' },
  { label: 'Blog', href: '/blog/' },
  { label: 'Docs', href: '/docs/' },
  { label: 'Downloads', href: '/downloads/' },
];

const DESCRIPTION =
  'Embedded document database in a single .docslite file — Mongo-ish queries, updates and deletes in one small Rust binary.';

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/docslite/'),
  title: {
    default: 'docslite — documents in a file, queries in a binary',
    template: '%s — docslite',
  },
  description: DESCRIPTION,
  keywords: [
    'embedded database',
    'document database',
    'MongoDB alternative',
    'JSON database',
    'Rust',
    'CLI',
    'local-first',
  ],
  authors: [{ name: 'hieudoan', url: 'https://github.com/hieudoanm/docslite' }],
  category: 'software',
  openGraph: {
    siteName: 'docslite',
    type: 'website',
    title: 'docslite — documents in a file, queries in a binary',
    description: DESCRIPTION,
    url: 'https://hieudoanm.github.io/docslite/',
    images: ['/og.png'],
  },
  twitter: { card: 'summary_large_image', images: ['/og.png'] },
  icons: {
    icon: [
      { url: `${BASE}/favicon.ico`, sizes: 'any' },
      { url: `${BASE}/favicon.svg`, type: 'image/svg+xml' },
    ],
  },
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: 'docslite',
      url: 'https://hieudoanm.github.io/docslite/',
      description: DESCRIPTION,
    },
    {
      '@type': 'SoftwareApplication',
      name: 'docslite',
      applicationCategory: 'DeveloperApplication',
      description: DESCRIPTION,
      url: 'https://hieudoanm.github.io/docslite/',
      codeRepository: 'https://github.com/hieudoanm/docslite',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

interface RootLayoutProps {
  children: ReactNode;
}

const RootLayout: FC<RootLayoutProps> = ({ children }) => (
  <html
    lang="en"
    data-theme="docslite-light"
    suppressHydrationWarning
    className={`scroll-smooth antialiased motion-reduce:scroll-auto ${inter.className}`}>
    <body
      className="bg-base-100 text-base-content m-0 leading-relaxed"
      suppressHydrationWarning>
      <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
      />
      <Navbar
        name="docslite"
        logoSrc={LOGO}
        links={NAV_LINKS}
        githubUrl={GITHUB}
      />
      {children}
      <Footer
        name="docslite"
        tagline="documents in a file, queries in a binary"
        githubUrl={GITHUB}
      />
    </body>
  </html>
);

export default RootLayout;
