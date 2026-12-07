import type { Metadata, NextPage } from 'next';
import Link from 'next/link';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';
import {
  PiDatabase,
  PiGitBranch,
  PiMagnifyingGlass,
  PiNotePencil,
  PiTerminalWindow,
  PiFileJs,
  PiShieldCheck,
  PiStack,
} from 'react-icons/pi';

export const metadata: Metadata = {
  alternates: { canonical: '/' },
};

const GITHUB = 'https://github.com/hieudoanm/docslite';

const FEATURES: Feature[] = [
  {
    icon: PiDatabase,
    title: 'Documents, not rows',
    body: 'Store JSON objects in named collections — nested fields, arrays and mixed shapes, no schema to migrate.',
  },
  {
    icon: PiMagnifyingGlass,
    title: 'Mongo-ish queries',
    body: '$gt, $gte, $lt, $lte, $in, $nin, $exists, $regex, $size, $all, $elemMatch, $type, $expr — plus $and/$or/$nor and dotted paths like items.0.qty.',
  },
  {
    icon: PiNotePencil,
    title: 'Update operators',
    body: '$set, $unset, $inc, $mul, $push, $pull, $addToSet, $rename — dotted paths create missing parents; update one doc or all matches.',
  },
  {
    icon: PiGitBranch,
    title: 'Single file',
    body: 'The whole database is one .docslite file — a compact redb binary, written incrementally so a crash never leaves a half-written DB.',
  },
  {
    icon: PiFileJs,
    title: 'Library or CLI',
    body: 'Use docslite-core as a Rust dependency, or drive everything from the docslite binary — same engine.',
  },
  {
    icon: PiTerminalWindow,
    title: 'Sort, skip, limit',
    body: 'FindOpts takes multi-key sorts and pagination — page through results without loading everything.',
  },
  {
    icon: PiShieldCheck,
    title: 'No server, no deps',
    body: 'A single static Rust binary. No daemon, no network, no runtime dependencies — data stays in your repo.',
  },
  {
    icon: PiStack,
    title: 'Small enough to audit',
    body: 'The core is a few hundred lines you can read in an afternoon — queries, updates and the whole storage format included.',
  },
];

const HERO_LINES = [
  '$ docslite --db app.docslite insert users \'{"name":"ada","age":30}\'',
  '18eefd7e27ce74f80',
  '$ docslite --db app.docslite find users \'{"age":{"$gte":18}}\'',
  '[',
  '  {',
  '    "_id": "18eefd7e27ce74f80",',
  '    "age": 30,',
  '    "name": "ada"',
  '  }',
  ']',
];

const DEMO_TERMINALS: {
  caption: string;
  lines: string[];
}[] = [
  {
    caption: 'Insert & query',
    lines: [
      '$ docslite --db demo.docslite insert users \'{"name":"ada","age":30,"city":"HN"}\'',
      '18eefd7e27ce74f80',
      '$ docslite --db demo.docslite find users \'{"age":{"$gte":30}}\'',
      '[',
      '  {',
      '    "_id": "18eefd7e27ce74f80",',
      '    "age": 30,',
      '    "city": "HN",',
      '    "name": "ada"',
      '  }',
      ']',
    ],
  },
  {
    caption: 'Update operators',
    lines: [
      '$ docslite --db demo.docslite update-many users \'{"city":"SG"}\' \'{"$set":{"vip":true},"$push":{"tags":"early"}}\'',
      '2',
      '$ docslite --db demo.docslite count users',
      '3',
    ],
  },
  {
    caption: 'Logical queries',
    lines: [
      '$ docslite --db demo.docslite find users \'{"$or":[{"age":{"$lt":30}},{"vip":true}]}\'',
      '[',
      '  {',
      '    "_id": "18eefd7e2affb7b80",',
      '    "age": 24,',
      '    "city": "SG",',
      '    "name": "minh",',
      '    "tags": [',
      '      "early"',
      '    ],',
      '    "vip": true',
      '  },',
      '  {',
      '    "_id": "18eefd7e2c4da0300",',
      '    "age": 27,',
      '    "city": "SG",',
      '    "name": "linh",',
      '    "tags": [',
      '      "early"',
      '    ],',
      '    "vip": true',
      '  }',
      ']',
    ],
  },
  {
    caption: 'Nested paths',
    lines: [
      '$ docslite --db demo.docslite find orders \'{"items.0.sku":"a","total":{"$gt":100}}\'',
      '[',
      '  {',
      '    "_id": "18eefd7e2dcbc0680",',
      '    "items": [',
      '      {',
      '        "qty": 2,',
      '        "sku": "a"',
      '      }',
      '    ],',
      '    "total": 250',
      '  }',
      ']',
    ],
  },
];

const INSTALL_LINES = [
  '$ cargo install --git https://github.com/hieudoanm/docslite docslite-cli',
  '    Installed package `docslite-cli v0.0.1`',
  '$ docslite --db app.docslite insert users \'{"name":"ada"}\'',
  '18eefd7e27ce74f80',
];

const HomePage: NextPage = () => (
  <main>
    <Hero
      title="Documents in a file, queries in a binary."
      description="A Mongo-ish document database that lives in one .docslite file — insert, query, update and delete from a single Rust CLI, a local studio UI, or as a library."
      primary={{ label: 'Get started', href: '#install' }}
      secondary={{ label: 'See it in action', href: '#demo' }}
      stats={[
        { value: '1', label: 'binary file' },
        { value: '16', label: 'query operators' },
        { value: '0', label: 'network calls' },
      ]}>
      <Terminal lines={HERO_LINES} />
    </Hero>

    <Features
      title="Mongo-style documents without the server."
      description="Collections of JSON objects, dotted-path queries, update operators — persisted to a file you can diff, back up and commit."
      features={FEATURES}
    />

    <section id="demo" className="bg-base-200 py-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="See it in action"
          description="Real CLI output — inserts, queries, updates and deletes."
        />
        <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
          {DEMO_TERMINALS.map((t) => (
            <Terminal key={t.caption} lines={t.lines} />
          ))}
        </div>
      </div>
    </section>

    <section id="install" className="py-20">
      <div className="mx-auto w-full max-w-3xl px-5">
        <SectionHead
          title="Install from source"
          description="One workspace, two crates — no runtime dependencies beyond Cargo."
        />
        <Terminal lines={INSTALL_LINES} />
        <p className="text-base-content/60 mt-6 text-center text-sm">
          Prebuilt binaries for macOS, Windows and Linux are on the{' '}
          <Link href="/downloads/" className="text-primary font-semibold">
            downloads page
          </Link>
          , or install straight from the release:{' '}
          <code className="bg-base-300 rounded px-1.5 py-0.5 font-mono text-xs">
            curl -fsSL {GITHUB}/raw/master/scripts/install.sh | bash
          </code>
          . Prefer source? Clone and build:{' '}
          <code className="bg-base-300 rounded px-1.5 py-0.5 font-mono text-xs">
            git clone https://github.com/hieudoanm/docslite && cd docslite &&
            cargo build --release
          </code>{' '}
          — the binary lands in{' '}
          <code className="bg-base-300 rounded px-1.5 py-0.5 font-mono text-xs">
            target/release/docslite
          </code>
          . See the{' '}
          <a
            href={`${GITHUB}#readme`}
            target="_blank"
            rel="noreferrer"
            className="text-primary font-semibold">
            README
          </a>{' '}
          for details.
        </p>
      </div>
    </section>

    <CTA
      title="Ready to skip the database server?"
      description="One binary, fully offline — documents, queries and updates in a single .docslite file."
      primary={{ label: 'View on GitHub', href: GITHUB }}
      secondary={{ label: 'Read the README', href: `${GITHUB}#readme` }}
    />
  </main>
);

export default HomePage;
