import type { Metadata } from 'next';
import type { FC } from 'react';
import { Playground } from './playground';

export const metadata: Metadata = {
  title: 'Demo',
  description:
    'Try docslite in the browser — the same query and update DSL as the CLI, running on WebAssembly.',
};

const DemoPage: FC = () => <Playground />;

export default DemoPage;
