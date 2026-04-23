#![cfg(test)]

use crate::types::{DataKey, ReflectorAsset};
use soroban_sdk::{testutils::Address as _, Address, Env, Symbol, IntoVal};

#[test]
fn test_data_key_serialization_no_collisions() {
    let env = Env::default();
    
    // Create diverse keys
    let market_id = Symbol::new(&env, "market_1");
    let event_id = Symbol::new(&env, "market_1"); // Same ID to test namespace collision
    let user = Address::generate(&env);
    
    let key_market = DataKey::Market(market_id.clone());
    let key_event = DataKey::Event(event_id.clone());
    
    let key_admin = DataKey::Admin;
    let key_storage_config = DataKey::StorageConfig;
    
    let key_balance = DataKey::Balance(user.clone(), ReflectorAsset::Stellar);
    let key_active_events = DataKey::ActiveEvents(user.clone());
    
    let key_archive = DataKey::Archive(market_id.clone(), 1234567890);
    let key_migration = DataKey::Migration(market_id.clone());
    
    let key_compressed = DataKey::Compressed(market_id.clone());
    let key_compressed_ref = DataKey::CompressedRef(market_id.clone());
    
    // Store all of them in environment storage
    env.storage().persistent().set(&key_market, &1i32);
    env.storage().persistent().set(&key_event, &2i32);
    env.storage().persistent().set(&key_admin, &3i32);
    env.storage().persistent().set(&key_storage_config, &4i32);
    env.storage().persistent().set(&key_balance, &5i32);
    env.storage().persistent().set(&key_active_events, &6i32);
    env.storage().persistent().set(&key_archive, &7i32);
    env.storage().persistent().set(&key_migration, &8i32);
    env.storage().persistent().set(&key_compressed, &9i32);
    env.storage().persistent().set(&key_compressed_ref, &10i32);

    // Verify they do not collide by reading them back
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_market).unwrap(), 1);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_event).unwrap(), 2);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_admin).unwrap(), 3);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_storage_config).unwrap(), 4);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_balance).unwrap(), 5);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_active_events).unwrap(), 6);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_archive).unwrap(), 7);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_migration).unwrap(), 8);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_compressed).unwrap(), 9);
    assert_eq!(env.storage().persistent().get::<_, i32>(&key_compressed_ref).unwrap(), 10);
    
    // Specifically test that Market(ID) and Event(ID) with the SAME ID don't collide
    // because Soroban SDK includes the enum variant in the key structure.
    assert_ne!(key_market.into_val(&env), key_event.into_val(&env));
}
