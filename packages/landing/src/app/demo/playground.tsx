'use client';

import init, {
  collections,
  count,
  drop_collection,
  export_db,
  find,
  insert,
  open,
  remove,
} from '@docslite/wasm';
import { useEffect, useMemo, useState } from 'react';
import type { FC } from 'react';
import {
  PiArrowCounterClockwise,
  PiDatabase,
  PiDownloadSimple,
  PiTrash,
} from 'react-icons/pi';

const LS_KEY = 'docslite-demo-db';

const SEED = JSON.stringify({
  users: [
    { name: 'ada', age: 30, city: 'HN', tags: ['eng'] },
    { name: 'bob', age: 24, city: 'SG', tags: ['design'] },
    { name: 'cat', age: 41, city: 'HN', tags: ['eng', 'ops'] },
  ],
});

// Every wasm export returns a JSON string; failures are {"error": "..."}.
const call = (fn: () => unknown): unknown => {
  const out = fn();
  const parsed = typeof out === 'string' ? JSON.parse(out) : out;
  if (parsed && typeof parsed === 'object' && 'error' in parsed) {
    throw new Error(String((parsed as { error: unknown }).error));
  }
  return parsed;
};

const pretty = (v: unknown): string => JSON.stringify(v, null, 2);

const download = (filename: string, text: string, mime: string) => {
  const url = URL.createObjectURL(new Blob([text], { type: mime }));
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
};

const FILTER_EXAMPLES = [
  '{"age":{"$gte":30}}',
  '{"$or":[{"city":"HN"},{"vip":true}]}',
  '{"tags":{"$all":["eng"]}}',
];

interface Doc {
  _id?: string;
  [k: string]: unknown;
}

interface View {
  colls: string[];
  docs: Doc[];
  docCount: number;
  error: string;
}

const EMPTY_VIEW: View = { colls: [], docs: [], docCount: 0, error: '' };

export const Playground: FC = () => {
  const [ready, setReady] = useState(false);
  const [error, setError] = useState('');
  const [active, setActive] = useState('');
  const [filter, setFilter] = useState('{}');
  const [insertJson, setInsertJson] = useState(
    '{\n  "name": "",\n  "age": 0\n}'
  );
  const [flash, setFlash] = useState('');
  // Bumped after every mutation so the memo below re-reads the wasm store.
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let cancelled = false;
    const boot = async () => {
      await init();
      // A corrupt/old save falls back to the seed instead of crashing the page.
      const saved = localStorage.getItem(LS_KEY);
      try {
        call(() => open(saved ?? SEED));
      } catch {
        localStorage.removeItem(LS_KEY);
        call(() => open(SEED));
      }
      if (!cancelled) setReady(true);
    };
    void boot();
    return () => {
      cancelled = true;
    };
  }, []);

  const view = useMemo<View>(() => {
    if (!ready) return EMPTY_VIEW;
    try {
      const colls = call(() => collections()) as string[];
      const cur = active || colls[0] || '';
      if (!cur) return { colls, docs: [], docCount: 0, error: '' };
      return {
        colls,
        docs: call(() => find(cur, filter)) as Doc[],
        docCount: call(() => count(cur, filter)) as number,
        error: '',
      };
    } catch (e) {
      return {
        ...EMPTY_VIEW,
        error: e instanceof Error ? e.message : String(e),
      };
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps -- version re-reads the external wasm store after mutations
  }, [ready, active, filter, version]);

  const run = (fn: () => unknown, ok?: string) => {
    setError('');
    setFlash('');
    try {
      call(fn);
      if (ok) setFlash(ok);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
    setVersion((v) => v + 1);
  };

  const onInsert = () => {
    let doc: unknown;
    try {
      doc = JSON.parse(insertJson);
    } catch {
      setError('Insert payload is not valid JSON');
      return;
    }
    const target = active || view.colls[0] || '';
    if (!target) {
      setError('Pick or type a collection name first.');
      return;
    }
    run(() => insert(target, JSON.stringify(doc)), 'Inserted.');
    if (!active) setActive(target);
  };

  const onRemove = (id: string) =>
    run(
      () => remove(active || view.colls[0], JSON.stringify({ _id: id })),
      'Removed.'
    );

  const onDrop = () => {
    const target = active || view.colls[0];
    if (!target || !window.confirm(`Drop collection "${target}"?`)) return;
    run(() => drop_collection(target), 'Dropped.');
    setActive('');
  };

  const onExport = () => {
    try {
      const data = call(() => export_db());
      localStorage.setItem(LS_KEY, JSON.stringify(data));
      setFlash('Saved to this browser (localStorage).');
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const onExportDb = () => {
    try {
      // JSON inside a .docslite file is valid — the CLI upgrades it to binary on write.
      download(
        'demo.docslite',
        String(call(() => export_db())),
        'application/json'
      );
      setFlash('Downloaded demo.docslite.');
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const onExportJsonl = () => {
    try {
      const data = call(() => export_db()) as Record<string, Doc[]>;
      const lines = Object.entries(data).flatMap(([coll, docs]) =>
        docs.map((d) => JSON.stringify({ _collection: coll, ...d }))
      );
      download('demo.jsonl', lines.join('\n') + '\n', 'application/x-ndjson');
      setFlash(`Downloaded demo.jsonl (${lines.length} docs).`);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const onReset = () => {
    localStorage.removeItem(LS_KEY);
    call(() => open(SEED));
    setFilter('{}');
    setActive('');
    setFlash('Reset to sample data.');
    setVersion((v) => v + 1);
  };

  const current = active || view.colls[0] || '';

  if (!ready) {
    return (
      <main className="mx-auto flex min-h-[60vh] w-full max-w-6xl items-center justify-center px-5 py-20">
        <p className="text-base-content/60">Loading docslite.wasm…</p>
      </main>
    );
  }

  return (
    <main className="mx-auto w-full max-w-6xl px-5 py-16">
      <header className="mb-8">
        <p className="text-primary font-mono text-xs tracking-widest uppercase">
          Live demo
        </p>
        <h1 className="mt-2 text-3xl font-bold">docslite in your browser</h1>
        <p className="text-base-content/60 mt-2 max-w-2xl">
          The same engine as the CLI, compiled to WebAssembly. Everything below
          runs locally in this tab — insert, query, update and delete against an
          in-memory <code>.docslite</code> database.
        </p>
      </header>

      {(error || view.error || flash) && (
        <div
          role="alert"
          className={`alert mb-6 ${error || view.error ? 'alert-error' : 'alert-success'}`}>
          <span>{error || view.error || flash}</span>
        </div>
      )}

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-[220px_1fr]">
        <aside className="space-y-2">
          <p className="text-base-content/60 px-1 font-mono text-xs tracking-widest uppercase">
            Collections
          </p>
          {view.colls.length === 0 && (
            <p className="text-base-content/50 px-1 text-sm">Empty database.</p>
          )}
          {view.colls.map((c) => (
            <button
              key={c}
              type="button"
              onClick={() => setActive(c)}
              className={`btn btn-block justify-start gap-2 ${c === current ? 'btn-primary' : 'btn-ghost'}`}>
              <PiDatabase />
              <span className="font-mono text-sm">{c}</span>
            </button>
          ))}
          <form
            className="flex gap-1"
            onSubmit={(e) => {
              e.preventDefault();
              const name = new FormData(e.currentTarget).get('coll');
              if (typeof name === 'string' && name.trim())
                setActive(name.trim());
            }}>
            <input
              name="coll"
              className="input input-bordered input-sm w-full font-mono text-xs"
              placeholder="new collection"
              spellCheck={false}
            />
          </form>
          <div className="pt-2">
            <button
              type="button"
              onClick={onExport}
              className="btn btn-ghost btn-sm w-full justify-start gap-2">
              <PiDownloadSimple /> Save
            </button>
            <button
              type="button"
              onClick={onExportDb}
              className="btn btn-ghost btn-sm w-full justify-start gap-2">
              <PiDownloadSimple /> Export .docslite
            </button>
            <button
              type="button"
              onClick={onExportJsonl}
              className="btn btn-ghost btn-sm w-full justify-start gap-2">
              <PiDownloadSimple /> Export .jsonl
            </button>
            <button
              type="button"
              onClick={onReset}
              className="btn btn-ghost btn-sm w-full justify-start gap-2">
              <PiArrowCounterClockwise /> Reset
            </button>
          </div>
        </aside>

        <section className="space-y-6">
          {current ? (
            <>
              <div className="card border-base-300 bg-base-100 border">
                <div className="card-body gap-3">
                  <div className="flex items-center justify-between">
                    <h2 className="font-mono text-lg font-semibold">
                      {current}
                    </h2>
                    <div className="flex items-center gap-2">
                      <span className="text-base-content/60 text-sm">
                        {view.docCount} match{view.docCount === 1 ? '' : 'es'}
                      </span>
                      <button
                        type="button"
                        onClick={onDrop}
                        className="btn btn-ghost btn-sm btn-square"
                        title="Drop collection"
                        aria-label="Drop collection">
                        <PiTrash />
                      </button>
                    </div>
                  </div>
                  <label className="form-control w-full">
                    <span className="label-text mb-1 font-mono text-xs">
                      filter (JSON)
                    </span>
                    <textarea
                      className="textarea textarea-bordered w-full font-mono text-sm"
                      rows={3}
                      value={filter}
                      onChange={(e) => setFilter(e.target.value)}
                      spellCheck={false}
                    />
                  </label>
                  <p className="text-base-content/50 text-xs">
                    Try:{' '}
                    {FILTER_EXAMPLES.map((ex, i) => (
                      <span key={ex}>
                        {i > 0 && ', '}
                        <button
                          type="button"
                          onClick={() => setFilter(ex)}
                          className="badge badge-ghost hover:badge-primary cursor-pointer font-mono">
                          {ex}
                        </button>
                      </span>
                    ))}
                    .
                  </p>
                </div>
              </div>

              <div className="space-y-3">
                {view.docs.map((d) => (
                  <div
                    key={String(d._id)}
                    className="card border-base-300 bg-base-100 border">
                    <div className="card-body gap-2 p-4">
                      <div className="flex items-start justify-between gap-3">
                        <pre className="overflow-x-auto font-mono text-xs">
                          {pretty(d)}
                        </pre>
                        <button
                          type="button"
                          onClick={() => onRemove(String(d._id))}
                          className="btn btn-ghost btn-xs shrink-0"
                          title="Remove document">
                          <PiTrash />
                        </button>
                      </div>
                    </div>
                  </div>
                ))}
                {view.docs.length === 0 && (
                  <p className="text-base-content/50 py-6 text-center text-sm">
                    No documents match.
                  </p>
                )}
              </div>

              <div className="card border-base-300 bg-base-100 border">
                <div className="card-body gap-3">
                  <h2 className="font-mono text-sm font-semibold">
                    insert into <span className="text-primary">{current}</span>
                  </h2>
                  <textarea
                    className="textarea textarea-bordered w-full font-mono text-sm"
                    rows={4}
                    value={insertJson}
                    onChange={(e) => setInsertJson(e.target.value)}
                    spellCheck={false}
                  />
                  <div>
                    <button
                      type="button"
                      onClick={onInsert}
                      className="btn btn-primary btn-sm">
                      Insert
                    </button>
                  </div>
                </div>
              </div>
            </>
          ) : (
            <p className="text-base-content/50 py-10 text-center text-sm">
              No collections yet — insert a document to create one.
            </p>
          )}
        </section>
      </div>
    </main>
  );
};
