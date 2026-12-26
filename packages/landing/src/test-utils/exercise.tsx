import { act, fireEvent, render } from '@testing-library/react';
import type { ReactElement } from 'react';

const flush = () => new Promise((r) => setTimeout(r, 10));

/** Brute-force interaction pass: clicks buttons, fills inputs, toggles
 *  controls — meant to exercise client component handlers generically. */
export async function exercise(ui: ReactElement, rounds = 2): Promise<void> {
  render(ui);
  for (let round = 0; round < rounds; round++) {
    // fill inputs first so submit handlers have data to work with
    for (const el of Array.from(
      document.querySelectorAll<HTMLElement>(
        'input[type="text"], input[type="search"], input[type="number"], input[type="url"], input:not([type]), textarea'
      )
    )) {
      try {
        fireEvent.change(el as HTMLInputElement, { target: { value: 'test' } });
      } catch {
        /* noop */
      }
    }
    for (const el of Array.from(
      document.querySelectorAll<HTMLInputElement>('input[type="range"]')
    )) {
      try {
        fireEvent.change(el, { target: { value: '5' } });
      } catch {
        /* noop */
      }
    }
    for (const el of Array.from(
      document.querySelectorAll<HTMLSelectElement>('select')
    )) {
      for (const opt of Array.from(el.querySelectorAll('option'))) {
        try {
          fireEvent.change(el, { target: { value: opt.value } });
        } catch {
          /* noop */
        }
      }
    }
    for (const el of Array.from(
      document.querySelectorAll<HTMLFormElement>('form')
    )) {
      try {
        fireEvent.submit(el);
      } catch {
        /* noop */
      }
    }
    await act(async () => {
      await flush();
    });
    const clickables = Array.from(
      document.querySelectorAll<HTMLElement>(
        'button:not([disabled]), [role="button"], input[type="checkbox"], summary, a[href^="#"]'
      )
    );
    for (const el of clickables) {
      try {
        fireEvent.click(el);
      } catch {
        /* handler threw — fine */
      }
      await act(async () => {
        await flush();
      });
    }
    for (const el of Array.from(
      document.querySelectorAll<HTMLElement>('[tabindex], input, textarea')
    )) {
      try {
        fireEvent.keyDown(el, { key: 'Enter' });
      } catch {
        /* noop */
      }
    }
    await act(async () => {
      await flush();
    });
  }
}
