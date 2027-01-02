//! An unofficial Rust port of [psr/cache](https://github.com/php-fig/cache)
//! 3.0.0: the PSR-6 cache interfaces as Rust traits.
//!
//! ```
//! use php2rs_compatibility_tools::value::Value;
//! use php2rs_php_fig_cache::{CacheItemInterface, CacheItemPoolInterface, Throwable, Ttl};
//!
//! /// Works with every pool that has the PSR-6 interface.
//! fn answer(pool: &impl CacheItemPoolInterface) -> Result<Value, Throwable> {
//!     let mut item = pool.get_item(b"answer")?;
//!     if !item.is_hit() {
//!         item.set(Value::from(42)).expires_after(Some(Ttl::Seconds(3600)));
//!         pool.save(&item);
//!     }
//!     Ok(item.get())
//! }
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/php-fig--cache-rs/blob/main/docs/differences.md
//!
//! A key is a PHP string (bytes); a cached value is any PHP value
//! (`mixed`), a [`Value`]. The two exception interfaces have no
//! methods beyond `\Throwable`'s: an error a pool returns is any shared
//! Rust error, and an implementation reports which of the two interfaces
//! it implements through [`CACHE_EXCEPTION`] and [`INVALID_ARGUMENT_EXCEPTION`]
//! in its own `instanceof` answer.
//!
//! psr/cache copyright (c) 2015 PHP Framework Interoperability Group; MIT.
//!
//! Upstream: psr/cache src/CacheItemInterface.php src/CacheItemPoolInterface.php src/CacheException.php src/InvalidArgumentException.php

#![forbid(unsafe_code)]

use std::error::Error;
use std::sync;

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::date_interval::DateInterval;

/// `Psr\Cache\CacheItemInterface`.
pub const CACHE_ITEM_INTERFACE: &str = "Psr\\Cache\\CacheItemInterface";

/// `Psr\Cache\CacheItemPoolInterface`.
pub const CACHE_ITEM_POOL_INTERFACE: &str = "Psr\\Cache\\CacheItemPoolInterface";

/// `Psr\Cache\CacheException`, a `\Throwable`: any error a pool throws.
pub const CACHE_EXCEPTION: &str = "Psr\\Cache\\CacheException";

/// `Psr\Cache\InvalidArgumentException`, a `CacheException`: an invalid
/// key.
pub const INVALID_ARGUMENT_EXCEPTION: &str = "Psr\\Cache\\InvalidArgumentException";

/// A thrown `\Throwable`, shared as a PHP exception object is.
#[expect(
    clippy::disallowed_types,
    reason = "a thrown PHP exception object is shared by every holder of it"
)]
pub type Throwable = sync::Arc<dyn Error + Send + Sync + 'static>;

/// The `int|\DateInterval` of `expiresAfter()` (`null` is `None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ttl {
    /// A number of seconds.
    Seconds(i64),
    /// A `DateInterval`.
    Interval(DateInterval),
}

impl From<i64> for Ttl {
    fn from(seconds: i64) -> Self {
        Self::Seconds(seconds)
    }
}

impl From<DateInterval> for Ttl {
    fn from(interval: DateInterval) -> Self {
        Self::Interval(interval)
    }
}

/// `CacheItemInterface`: a key and its value in a cache.
///
/// Items are made by a pool; calling code does not build them. The
/// setters return the item, as PHP's `static` return lets calls chain.
pub trait CacheItemInterface {
    /// `getKey()`: the key, chosen by the implementing library and never
    /// changed.
    fn get_key(&self) -> &[u8];

    /// `get()`: the cached value, or `null` on a miss. `null` is also a
    /// value that can be cached: use [`is_hit`](Self::is_hit) to tell the
    /// two apart.
    fn get(&self) -> Value;

    /// `isHit()`: whether the lookup found the item.
    fn is_hit(&self) -> bool;

    /// `set($value)`: the value to store. It is saved only by the pool's
    /// `save()` or `saveDeferred()`.
    fn set(&mut self, value: Value) -> &mut Self;

    /// `expiresAt($expiration)`: the time the item expires; `None` is the
    /// pool's default. A `DateTime` is passed as the instant it holds
    /// (`date::object::DateTime::get()` of php2rs-compatibility-tools); the interface only reads it.
    fn expires_at(&mut self, expiration: Option<&DateTimeImmutable>) -> &mut Self;

    /// `expiresAfter($time)`: the time from now after which the item
    /// expires; `None` is the pool's default.
    fn expires_after(&mut self, time: Option<Ttl>) -> &mut Self;
}

/// `CacheItemPoolInterface`: a collection of items, the gateway to a
/// cache.
///
/// Methods take `&self`: a pool is a shared object, as a PHP object
/// handle is. The keys of `getItems()`'s result are the items' own keys,
/// [`CacheItemInterface::get_key`].
pub trait CacheItemPoolInterface: Send + Sync {
    /// The items this pool makes and saves.
    type Item: CacheItemInterface;

    /// `getItem($key)`: the item for the key, a miss when nothing is
    /// cached. Errs with an `InvalidArgumentException` for an illegal key.
    fn get_item(&self, key: &[u8]) -> Result<Self::Item, Throwable>;

    /// `getItems($keys)`: an item for every key, in the keys' order, a miss
    /// for each key not found. Errs with an `InvalidArgumentException` if
    /// any key is illegal.
    fn get_items(&self, keys: &[&[u8]]) -> Result<Vec<Self::Item>, Throwable>;

    /// `hasItem($key)`: whether an item is cached for the key. Errs with
    /// an `InvalidArgumentException` for an illegal key.
    fn has_item(&self, key: &[u8]) -> Result<bool, Throwable>;

    /// `clear()`: deletes every item; `true` on success.
    fn clear(&self) -> bool;

    /// `deleteItem($key)`: deletes the item; `true` on success. Errs with
    /// an `InvalidArgumentException` for an illegal key.
    fn delete_item(&self, key: &[u8]) -> Result<bool, Throwable>;

    /// `deleteItems($keys)`: deletes the items; `true` on success. Errs
    /// with an `InvalidArgumentException` if any key is illegal.
    fn delete_items(&self, keys: &[&[u8]]) -> Result<bool, Throwable>;

    /// `save($item)`: saves the item now; `true` on success.
    fn save(&self, item: &Self::Item) -> bool;

    /// `saveDeferred($item)`: sets the item to be saved later; `false` if
    /// it could not be queued or the commit was tried and failed.
    fn save_deferred(&self, item: &Self::Item) -> bool;

    /// `commit()`: saves every deferred item; `true` when all were saved
    /// or none was deferred.
    fn commit(&self) -> bool;
}
