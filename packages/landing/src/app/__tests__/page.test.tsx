import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Home from '../page';

describe('Home', () => {
  it('renders the hero, features, demo and install sections', () => {
    render(<Home />);
    expect(
      screen.getByRole('heading', {
        level: 1,
        name: /documents in a file/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /see it in action/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /install from source/i })
    ).toBeInTheDocument();
  });

  it('links to the downloads page', () => {
    render(<Home />);
    expect(
      screen.getByRole('link', { name: /downloads page/i })
    ).toHaveAttribute('href', '/downloads');
  });

  it('shows real CLI commands in the install terminal', () => {
    const { container } = render(<Home />);
    expect(container.textContent).toContain('cargo install --git');
    expect(container.textContent).toContain('docslite --db');
  });
});
