# Differences from PHP

This is the list of the known differences between `php2rs-php-fig-cache` and `psr/cache` 3.0.0.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `get()` and `set()` take any value; `expiresAfter()` takes an int, a `DateInterval` or null. | The value is a `Value`. The lifetime is `Option<Ttl>` with one variant for each type. Another type does not compile. | Rust types. | `main.rs::a_ttl_is_seconds_or_an_interval`, Types |
| 2 | `CacheException` and `InvalidArgumentException` are interfaces that an exception class implements. | They are constants with the names. A pool returns any shared Rust error, and the error itself says which interface it has. | The interfaces add no method to `\Throwable`. | `main.rs::an_illegal_key_is_an_error` |
| 3 | `getItems()` returns an array or a `Traversable`, which can load the items later. | It returns all items at once in a `Vec`, in the order of the keys. | A simpler Rust type. The pools of Symfony give the same items. | Types |
| 4 | One pool can return different classes of items. | A pool names one item type (`CacheItemPoolInterface::Item`), and `save()` takes only that type. | `save()` needs the item type of its own pool. | Types |
