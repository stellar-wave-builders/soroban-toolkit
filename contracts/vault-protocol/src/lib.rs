#![no_std]
use soroban-sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
pub enum DataKey {
    Admin,
    Token,
    ReleaseTime,
    Balance,
}

#[contract]
pub struct VaultContract;

#[contractimpl]
impl VaultContract {
    /// Initialize the vault with an admin, a token to accept, and a release timestamp
    pub fn initialize(env: Env, admin: Address, token: Address, release_time: u64) {
        assert!(
            !env.storage().instance().has(&DataKey::Admin),
            "Already initialized"
        );
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::ReleaseTime, &release_time);
        env.storage().instance().set(&DataKey::Balance, &0i128);
    }

    /// Deposit a Stellar Asset (SAC) into the vault
    pub fn deposit(env: Env, from: Address, amount: i128) {
        from.require_auth();

        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let client = token::Client::new(&env, &token_addr);

        client.transfer(&from, &env.current_contract_address(), &amount);

        let mut balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
        balance += amount;
        env.storage().instance().set(&DataKey::Balance, &balance);
    }

    /// Release funds based on timestamp, callable only by the admin
    pub fn release(env: Env) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let release_time: u64 = env.storage().instance().get(&DataKey::ReleaseTime).unwrap();
        let current_time = env.ledger().timestamp();

        assert!(current_time >= release_time, "Funds are still locked");

        let balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
        assert!(balance > 0, "No funds to release");

        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let client = token::Client::new(&env, &token_addr);

        client.transfer(&env.current_contract_address(), &admin, &balance);

        env.storage().instance().set(&DataKey::Balance, &0i128);
    }
}
