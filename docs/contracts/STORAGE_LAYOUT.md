# Persistent Storage Key Layout

This document describes the persistent storage key layout used in the Predictify Hybrid Soroban smart contracts. It enumerates the existing keys and outlines the constraints for managing storage collisions and migrations.

## DataKey Enum
To prevent key collisions across modules, all persistent keys should be encapsulated in the `DataKey` enum (defined in `contracts/predictify-hybrid/src/types.rs`). Soroban's native SDK securely serializes enum tags, ensuring each variant operates within an isolated namespace.

```rust
pub enum DataKey {
    Admin,
    StorageConfig,
    Market(Symbol),
    Event(Symbol),
    Balance(Address, ReflectorAsset),
    ActiveEvents(Address),
    Archive(Symbol, u64),
    Migration(Symbol),
    Compressed(Symbol),
    CompressedRef(Symbol),
    GlobalAssets,
    EventAssets(Symbol),
    VersionHistory,
    Whitelisted(Address),
    Blacklisted(Address),
    FeeConfig,
}
```

### Constraints for Struct Fields
When extending or adding new fields to primary data types like `Market` or `Event`, or any `contracttype` struct:

1. **Backward Compatibility**: Adding fields to an existing struct breaks backward compatibility for previously persisted data. 
2. **Migrations**: When adding a new field, create a new struct (e.g., `MarketV2`) and define a state migration function to lazily upgrade `MarketV1` to `MarketV2` when it is loaded.
3. **Avoid Tuple Abuse**: Complex nested tuples should be avoided for primary keys. Use named structures or explicitly defined `DataKey` enum variants.

## Migration Safety
When updating a contract, always ensure `cargo test` and storage compatibility checks are run against previous versions. Do not redefine enum tags/variants for existing entries in `DataKey`, as the SDK relies on variant order/indices during decoding. Append new keys at the end of the `DataKey` enum or use explicit integer discriminants if your Soroban SDK version supports them.
