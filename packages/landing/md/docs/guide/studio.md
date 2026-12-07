---
title: Studio
order: 5
---

# Studio

`docslite studio` serves a small web UI over the database file — a
Mongo-Compass-lite for browsing collections, running queries, inserting and
deleting documents.

```bash
docslite --db app.docslite studio            # http://127.0.0.1:7700
docslite --db app.docslite studio --port 8080
```

The UI binds to `127.0.0.1` only. It shows:

- a sidebar of collections with document counts,
- a JSON filter box — the full query language works (`{"age":{"$gte":30}}`,
  `$or`, dotted paths, `$expr`),
- a paged document grid (200 per page) with per-row delete,
- an insert panel for new documents.

Under the hood it is a std-only HTTP server inside the CLI binary — no Node.js,
no build step, no external assets. The page is a single embedded HTML file.

!!! note `studio` holds the file lock for its whole lifetime — other `docslite`
commands on the same file will fail with a "locked" error until it exits.
