<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# PSR-6 cache interfaces

A port of `psr/cache` 3.0.0 (`aa5030cf`), as
installed by symfony/demo. MIT; psr/cache copyright PHP Framework
Interoperability Group. Unofficial.

| Contract | Source | Evidence |
|---|---|---|
| `CacheItemInterface`: `getKey()`, `get()` (a `Value` of php2rs-compatibility-tools), `isHit()`, and the chaining setters `set()`, `expiresAt()` (a `DateTimeImmutable` of the module `date` or `None`) and `expiresAfter()` (seconds, a `DateInterval` of the module `value`, or `None`) | `CacheItemInterface.php` | `tests/main.rs` implements it |
| `CacheItemPoolInterface`: `getItem()`, `getItems()`, `hasItem()`, `clear()`, `deleteItem()`, `deleteItems()`, `save()`, `saveDeferred()`, `commit()`; the key methods err for an illegal key | `CacheItemPoolInterface.php` | `tests/main.rs` implements it |
| The names of `CacheException` and `InvalidArgumentException`, for implementations' `instanceof` | `CacheException.php`, `InvalidArgumentException.php` | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/cache.tsv` is
empty). Keys are PHP strings (bytes). A pool names the item type it makes
(`CacheItemPoolInterface::Item`), so `getItem()` returns that type and
`save()` takes it; `getItems()` returns the items in the keys' order,
each carrying its key. The exception interfaces add nothing to
`\Throwable`, so there is no Rust type for them: a pool returns any shared
error, and says through its own `instanceof` answer which interface that
error implements.
