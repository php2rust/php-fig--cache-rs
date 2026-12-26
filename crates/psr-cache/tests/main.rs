//! The one test binary: an in-memory pool written against the traits, to
//! check that they can be implemented and used as PSR-6 describes. The
//! package has no PHPUnit tests upstream.
//!
//! Upstream: none

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::{Mutex, MutexGuard};

use php2rs_compatibility_tools::date as php_date;
use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::date_interval::DateInterval;
use php2rs_php_fig_cache::{CacheItemInterface, CacheItemPoolInterface, Throwable, Ttl};

#[derive(Clone, Debug)]
struct Item {
    key: Vec<u8>,
    value: Value,
    hit: bool,
    ttl: Option<Ttl>,
}

impl CacheItemInterface for Item {
    fn get_key(&self) -> &[u8] {
        &self.key
    }

    fn get(&self) -> Value {
        if self.hit {
            self.value.clone()
        } else {
            Value::Null
        }
    }

    fn is_hit(&self) -> bool {
        self.hit
    }

    fn set(&mut self, value: Value) -> &mut Self {
        self.value = value;
        self
    }

    fn expires_at(&mut self, _: Option<&php_date::DateTimeImmutable>) -> &mut Self {
        self
    }

    fn expires_after(&mut self, time: Option<Ttl>) -> &mut Self {
        self.ttl = time;
        self
    }
}

#[derive(Default)]
struct Pool {
    saved: Mutex<HashMap<Vec<u8>, Value>>,
    deferred: Mutex<Vec<Item>>,
}

#[derive(Debug)]
struct BadKey;

impl fmt::Display for BadKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Cache key must not be empty")
    }
}

impl Error for BadKey {}

fn check(key: &[u8]) -> Result<(), Throwable> {
    if key.is_empty() {
        Err(Throwable::from(Box::<dyn Error + Send + Sync>::from(
            BadKey,
        )))
    } else {
        Ok(())
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a test pool; a poisoned lock fails the test"
)]
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap()
}

impl CacheItemPoolInterface for Pool {
    type Item = Item;

    fn get_item(&self, key: &[u8]) -> Result<Item, Throwable> {
        check(key)?;
        let value = lock(&self.saved).get(key).cloned();
        Ok(Item {
            key: key.to_vec(),
            hit: value.is_some(),
            value: value.unwrap_or_default(),
            ttl: None,
        })
    }

    fn get_items(&self, keys: &[&[u8]]) -> Result<Vec<Item>, Throwable> {
        keys.iter().map(|k| self.get_item(k)).collect()
    }

    fn has_item(&self, key: &[u8]) -> Result<bool, Throwable> {
        check(key)?;
        Ok(lock(&self.saved).contains_key(key))
    }

    fn clear(&self) -> bool {
        lock(&self.saved).clear();
        true
    }

    fn delete_item(&self, key: &[u8]) -> Result<bool, Throwable> {
        check(key)?;
        lock(&self.saved).remove(key);
        Ok(true)
    }

    fn delete_items(&self, keys: &[&[u8]]) -> Result<bool, Throwable> {
        keys.iter().try_for_each(|k| check(k))?;
        keys.iter()
            .try_for_each(|k| self.delete_item(k).map(drop))?;
        Ok(true)
    }

    fn save(&self, item: &Item) -> bool {
        lock(&self.saved).insert(item.key.clone(), item.value.clone());
        true
    }

    fn save_deferred(&self, item: &Item) -> bool {
        lock(&self.deferred).push(item.clone());
        true
    }

    fn commit(&self) -> bool {
        let items: Vec<Item> = lock(&self.deferred).drain(..).collect();
        items.iter().all(|item| self.save(item))
    }
}

#[test]
fn miss_save_hit_delete() {
    let pool = Pool::default();
    let mut item = pool.get_item(b"foo").unwrap();
    assert!(!item.is_hit());
    assert!(matches!(item.get(), Value::Null));
    item.set(Value::Int(42)).expires_after(Some(Ttl::from(60)));
    assert_eq!(item.ttl, Some(Ttl::Seconds(60)));
    assert!(pool.save(&item));
    let found = pool.get_item(b"foo").unwrap();
    assert!(found.is_hit());
    assert!(matches!(found.get(), Value::Int(42)));
    assert!(pool.has_item(b"foo").unwrap());
    assert!(pool.delete_item(b"foo").unwrap());
    assert!(!pool.has_item(b"foo").unwrap());
}

#[test]
fn deferred_items_are_saved_on_commit() {
    let pool = Pool::default();
    let mut item = pool.get_item(b"bar").unwrap();
    item.set(Value::Bool(true));
    assert!(pool.save_deferred(&item));
    assert!(!pool.has_item(b"bar").unwrap());
    assert!(pool.commit());
    let items = pool.get_items(&[b"bar", b"baz"]).unwrap();
    assert_eq!(
        items.iter().map(Item::is_hit).collect::<Vec<_>>(),
        [true, false]
    );
    assert_eq!(items[1].get_key(), b"baz");
}

#[test]
fn an_illegal_key_is_an_error() {
    let pool = Pool::default();
    let error = pool.get_item(b"").unwrap_err();
    assert_eq!(error.to_string(), "Cache key must not be empty");
    assert!(pool.delete_items(&[b"ok", b""]).is_err());
}

#[test]
fn a_ttl_is_seconds_or_an_interval() {
    let interval = DateInterval::new(b"PT1H").unwrap().unwrap();
    assert_eq!(Ttl::from(interval), Ttl::Interval(interval));
    assert_eq!(Ttl::from(3600), Ttl::Seconds(3600));
}
