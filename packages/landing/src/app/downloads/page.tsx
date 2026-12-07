import type { Metadata } from 'next';
import type { FC } from 'react';

import {
  PiAppleLogo,
  PiCommand,
  PiFileJs,
  PiFilePy,
  PiLinuxLogo,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download docslite — documents in a file, queries in a binary — for macOS, Windows, and Linux.',
  alternates: { canonical: '/downloads/' },
};

const GITHUB = 'https://github.com/hieudoanm/docslite';
const RELEASES = `${GITHUB}/releases/latest/download`;
const RELEASE_PAGE = `${GITHUB}/releases/latest`;
const INSTALL_SH = `curl -fsSL ${GITHUB}/raw/master/scripts/install.sh`;

const CLI: DownloadCell[] = [
  {
    name: 'macOS (Silicon)',
    icon: PiAppleLogo,
    desc: 'Apple Silicon Macs — M1 and later.',
    assets: [
      {
        label: 'Apple Silicon',
        href: `${RELEASES}/cli-docslite-aarch64-apple-darwin`,
      },
    ],
  },
  {
    name: 'macOS (Intel)',
    icon: PiAppleLogo,
    desc: 'Intel-based Macs.',
    assets: [
      {
        label: 'Intel',
        href: `${RELEASES}/cli-docslite-x86_64-apple-darwin`,
      },
    ],
  },
  {
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 GNU/Linux distributions.',
    assets: [
      {
        label: 'x86_64',
        href: `${RELEASES}/cli-docslite-x86_64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'Windows',
    icon: PiWindowsLogo,
    desc: 'Windows 10/11, x86_64.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/cli-docslite-x86_64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const WASM: DownloadCell[] = [
  {
    name: 'Browser / Node',
    icon: PiFileJs,
    desc: 'wasm-bindgen bundle (@docslite/sdk) — unzip and serve statically, or init() from a URL.',
    assets: [
      {
        label: 'docslite-sdk-wasm-latest.zip',
        href: `${RELEASES}/docslite-sdk-wasm-latest.zip`,
      },
    ],
  },
];

const PYTHON: DownloadCell[] = [
  {
    name: 'Python SDK',
    icon: PiFilePy,
    desc: 'Source distribution (sdist) — pip builds it with your local Rust toolchain. Python 3.11+.',
    assets: [
      {
        label: 'docslite-sdk-py-latest.tar.gz',
        href: `${RELEASES}/docslite-sdk-py-latest.tar.gz`,
      },
    ],
  },
];

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download docslite"
    tagline="Documents, queries and updates in a single static binary — fully offline."
    releaseUrl={RELEASE_PAGE}
    sections={[
      { icon: PiTerminal, title: 'CLI', cells: CLI, dropdown: true },
      { icon: PiFileJs, title: 'WASM', cells: WASM, dropdown: true },
      { icon: PiFilePy, title: 'Python', cells: PYTHON, dropdown: true },
    ]}
    panels={[
      {
        icon: PiCommand,
        title: 'Install script',
        body: (
          <>
            Picks the right binary for your platform and installs it to{' '}
            <code>~/.local/bin</code>. Falls back to building from source if no
            prebuilt binary matches.
          </>
        ),
        command: INSTALL_SH,
      },
    ]}
  />
);

export default Downloads;
