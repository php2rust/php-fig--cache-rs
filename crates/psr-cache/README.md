<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-fig-cache

An unofficial Rust port of [psr/cache](https://github.com/php-fig/cache)
3.0.0: the PSR-6 cache interfaces as Rust traits.

[Documentation](https://docs.rs/php2rs-php-fig-cache) ·
[Source](https://github.com/php2rust/php-fig--cache-rs/tree/main/crates/psr-cache) ·
[Original PHP package](https://github.com/php-fig/cache)

```toml
[dependencies]
php2rs-php-fig-cache = "0.1.0"
php2rs-compatibility-tools = "0.1.0"
```

```rust
use php2rs_compatibility_tools::value::Value;
use php2rs_php_fig_cache::{CacheItemInterface, CacheItemPoolInterface, Throwable, Ttl};

/// Works with every pool that has the PSR-6 interface.
fn answer(pool: &impl CacheItemPoolInterface) -> Result<Value, Throwable> {
    let mut item = pool.get_item(b"answer")?;
    if !item.is_hit() {
        item.set(Value::from(42)).expires_after(Some(Ttl::Seconds(3600)));
        pool.save(&item);
    }
    Ok(item.get())
}
```

Not affiliated with or endorsed by PHP-FIG (the PHP Framework Interoperability
Group). MIT, as the original: see LICENSE and LICENSE-UPSTREAM for the
licenses and copyright notices.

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
