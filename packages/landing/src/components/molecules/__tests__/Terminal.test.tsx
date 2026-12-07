import { render } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Terminal from '../Terminal';

describe('Terminal', () => {
  it('renders plain lines without a prompt', () => {
    const { container } = render(<Terminal lines={['hello world']} />);
    const pre = container.querySelector('pre');
    expect(pre).toBeInTheDocument();
    expect(pre).not.toHaveAttribute('data-prefix');
    expect(pre?.textContent).toBe('hello world');
  });

  it('marks prompt lines with data-prefix', () => {
    const { container } = render(
      <Terminal lines={['$ colors convert #fff', 'output']} />
    );
    const pres = container.querySelectorAll('pre');
    expect(pres).toHaveLength(2);
    expect(pres[0]).toHaveAttribute('data-prefix', '$');
    expect(pres[0].textContent).toContain('colors');
    expect(pres[1]).not.toHaveAttribute('data-prefix');
  });

  it('highlights flags, strings, urls and errors', () => {
    const { container } = render(
      <Terminal
        lines={[
          '$ cmd --flag "a string" https://example.com',
          'Error: something failed',
        ]}
      />
    );
    const spans = container.querySelectorAll('span');
    const classes = Array.from(spans).map((s) => s.className);
    expect(classes.some((c) => c.includes('text-amber-400'))).toBe(true);
    expect(classes.some((c) => c.includes('text-green-300'))).toBe(true);
    expect(classes.some((c) => c.includes('text-cyan-300'))).toBe(true);
    expect(classes.some((c) => c.includes('text-red-400'))).toBe(true);
  });

  it('applies the className prop', () => {
    const { container } = render(
      <Terminal lines={['x']} className="extra-class" />
    );
    expect(container.firstElementChild).toHaveClass('extra-class');
  });
});
