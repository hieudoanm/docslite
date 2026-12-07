"""Python SDK for docslite — an embedded document database in a single file.

Usage:

    import docslite

    db = docslite.connect("app.docslite")   # or docslite.Db.memory()
    db.insert("users", {"name": "Ada", "age": 36})
    db.find("users", {"age": {"$gte": 30}})
"""

import json

from docslite._core import _Db

__all__ = ["Db", "connect"]


def _dumps(v) -> str:
    return json.dumps(v, ensure_ascii=False)


def _loads(s):
    return json.loads(s)


class Db:
    """A docslite database backed by a file (or memory when ``memory=True``)."""

    def __init__(self, path: str):
        self._db = _Db(path)

    @staticmethod
    def memory() -> "Db":
        db = object.__new__(Db)
        db._db = _Db.memory()
        return db

    # -- writes ----------------------------------------------------------

    def insert(self, collection: str, doc: dict) -> str:
        return self._db.insert(collection, _dumps(doc))

    def insert_many(self, collection: str, docs: list[dict]) -> list[str]:
        return _loads(self._db.insert_many(collection, _dumps(docs)))

    def update(self, collection: str, filter: dict, update: dict) -> bool:
        return self._db.update(collection, _dumps(filter), _dumps(update))

    def update_many(self, collection: str, filter: dict, update: dict) -> int:
        return self._db.update_many(collection, _dumps(filter), _dumps(update))

    def upsert(self, collection: str, filter: dict, update: dict) -> str | None:
        return self._db.upsert(collection, _dumps(filter), _dumps(update))

    def replace_one(self, collection: str, filter: dict, doc: dict) -> bool:
        return self._db.replace_one(collection, _dumps(filter), _dumps(doc))

    def remove(self, collection: str, filter: dict) -> int:
        return self._db.remove(collection, _dumps(filter))

    def remove_one(self, collection: str, filter: dict) -> bool:
        return self._db.remove_one(collection, _dumps(filter))

    def drop(self, collection: str) -> bool:
        return self._db.drop(collection)

    def import_(self, data: dict) -> int:
        return getattr(self._db, "import")(_dumps(data))

    def compact(self) -> None:
        self._db.compact()

    # -- reads -----------------------------------------------------------

    def find(
        self,
        collection: str,
        filter: dict | None = None,
        *,
        sort: dict | None = None,
        skip: int = 0,
        limit: int | None = None,
        projection: dict | None = None,
    ) -> list[dict]:
        return _loads(
            self._db.find(
                collection,
                _dumps(filter or {}),
                _dumps(sort) if sort is not None else None,
                skip,
                limit,
                _dumps(projection) if projection is not None else None,
            )
        )

    def find_one(self, collection: str, filter: dict | None = None) -> dict | None:
        out = self._db.find_one(collection, _dumps(filter or {}))
        return _loads(out) if out is not None else None

    def distinct(self, collection: str, field: str) -> list:
        return _loads(self._db.distinct(collection, field))

    def count(self, collection: str, filter: dict | None = None) -> int:
        return self._db.count(collection, _dumps(filter or {}))

    def collections(self) -> list[str]:
        return _loads(self._db.collections())

    def export(self) -> dict:
        return _loads(self._db.export())


def connect(path: str) -> Db:
    """Open (or create) a docslite database file."""
    return Db(path)
