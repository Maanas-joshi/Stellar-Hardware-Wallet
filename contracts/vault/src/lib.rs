#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, Vec,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Owner,
    Guardians,
    RecoveryRequest,
    ReserveA,
    ReserveB,
    TokenA,
    TokenB,
}

#[contracttype]
#[derive(Clone)]
pub struct RecoveryRequest {
    pub new_owner: Address,
    pub approvals: Vec<Address>,
    pub timestamp: u64,
}

#[contract]
pub struct VaultContract;

#[contractimpl]
impl VaultContract {
    pub fn init(env: Env, owner: Address, token_a: Address, token_b: Address) {
        if env.storage().instance().has(&DataKey::Owner) {
            panic!("already initialized fam");
        }
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::TokenA, &token_a);
        env.storage().instance().set(&DataKey::TokenB, &token_b);
        env.storage().instance().set(&DataKey::ReserveA, &0i128);
        env.storage().instance().set(&DataKey::ReserveB, &0i128);
    }

    // add liquidity to the pool
    pub fn add_liquidity(env: Env, from: Address, amount_a: i128, amount_b: i128) {
        from.require_auth();

        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();
        let contract = env.current_contract_address();

        token::Client::new(&env, &token_a).transfer(&from, &contract, &amount_a);
        token::Client::new(&env, &token_b).transfer(&from, &contract, &amount_b);

        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap_or(0);
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap_or(0);

        env.storage().instance().set(&DataKey::ReserveA, &(reserve_a + amount_a));
        env.storage().instance().set(&DataKey::ReserveB, &(reserve_b + amount_b));
    }

    // swap token A for token B - hardware wallet must sign
    pub fn swap_a_for_b(env: Env, amount_in: i128, min_out: i128) -> i128 {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();
        owner.require_auth();

        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();
        let contract = env.current_contract_address();

        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();

        // x * y = k formula, 0.3% fee
        let amount_in_with_fee = amount_in * 997;
        let numerator = amount_in_with_fee * reserve_b;
        let denominator = (reserve_a * 1000) + amount_in_with_fee;
        let amount_out = numerator / denominator;

        if amount_out < min_out {
            panic!("slippage too high bruh");
        }

        // transfer tokens
        token::Client::new(&env, &token_a).transfer(&owner, &contract, &amount_in);
        token::Client::new(&env, &token_b).transfer(&contract, &owner, &amount_out);

        // update reserves
        env.storage().instance().set(&DataKey::ReserveA, &(reserve_a + amount_in));
        env.storage().instance().set(&DataKey::ReserveB, &(reserve_b - amount_out));

        amount_out
    }

    // swap token B for token A - hardware wallet must sign
    pub fn swap_b_for_a(env: Env, amount_in: i128, min_out: i128) -> i128 {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();
        owner.require_auth();

        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();
        let contract = env.current_contract_address();

        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();

        let amount_in_with_fee = amount_in * 997;
        let numerator = amount_in_with_fee * reserve_a;
        let denominator = (reserve_b * 1000) + amount_in_with_fee;
        let amount_out = numerator / denominator;

        if amount_out < min_out {
            panic!("slippage too high bruh");
        }

        token::Client::new(&env, &token_b).transfer(&owner, &contract, &amount_in);
        token::Client::new(&env, &token_a).transfer(&contract, &owner, &amount_out);

        env.storage().instance().set(&DataKey::ReserveA, &(reserve_a - amount_out));
        env.storage().instance().set(&DataKey::ReserveB, &(reserve_b + amount_in));

        amount_out
    }

    // withdraw from vault - only hardware wallet
    pub fn withdraw(env: Env, token_addr: Address, to: Address, amount: i128) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();
        owner.require_auth();
        let contract = env.current_contract_address();
        token::Client::new(&env, &token_addr).transfer(&contract, &to, &amount);
    }

    // deposit any token
    pub fn deposit(env: Env, from: Address, token_addr: Address, amount: i128) {
        from.require_auth();
        let contract = env.current_contract_address();
        token::Client::new(&env, &token_addr).transfer(&from, &contract, &amount);
    }

    pub fn set_guardians(env: Env, guardians: Vec<Address>) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();
        owner.require_auth();
        if guardians.len() > 5 { panic!("max 5 guardians dawg"); }
        env.storage().instance().set(&DataKey::Guardians, &guardians);
    }

    pub fn start_recovery(env: Env, guardian: Address, new_owner: Address) {
        guardian.require_auth();
        let guardians: Vec<Address> = env.storage().instance()
            .get(&DataKey::Guardians).unwrap_or(Vec::new(&env));

        let mut is_guardian = false;
        for g in guardians.iter() { if g == guardian { is_guardian = true; break; } }
        if !is_guardian { panic!("you aint no guardian bro"); }

        let mut request = env.storage().instance()
            .get(&DataKey::RecoveryRequest)
            .unwrap_or(RecoveryRequest {
                new_owner: new_owner.clone(),
                approvals: Vec::new(&env),
                timestamp: env.ledger().timestamp(),
            });

        let mut already = false;
        for a in request.approvals.iter() { if a == guardian { already = true; break; } }
        if !already { request.approvals.push_back(guardian); }
        env.storage().instance().set(&DataKey::RecoveryRequest, &request);
    }

    pub fn execute_recovery(env: Env) {
        let request: RecoveryRequest = env.storage().instance()
            .get(&DataKey::RecoveryRequest).expect("no recovery request");
        if request.approvals.len() < 3 { panic!("need 3 guardian approvals"); }
        if env.ledger().timestamp() < request.timestamp + 604800u64 {
            panic!("gotta wait 7 days homie");
        }
        env.storage().instance().set(&DataKey::Owner, &request.new_owner);
        env.storage().instance().remove(&DataKey::RecoveryRequest);
    }

    pub fn cancel_recovery(env: Env) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();
        owner.require_auth();
        env.storage().instance().remove(&DataKey::RecoveryRequest);
    }

    // view functions
    pub fn get_owner(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Owner).unwrap()
    }

    pub fn get_reserves(env: Env) -> (i128, i128) {
        let a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap_or(0);
        let b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap_or(0);
        (a, b)
    }

    pub fn get_tokens(env: Env) -> (Address, Address) {
        let a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();
        (a, b)
    }

    pub fn get_swap_quote(env: Env, amount_in: i128, a_to_b: bool) -> i128 {
        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap_or(0);
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap_or(0);

        if a_to_b {
            let amount_in_with_fee = amount_in * 997;
            (amount_in_with_fee * reserve_b) / ((reserve_a * 1000) + amount_in_with_fee)
        } else {
            let amount_in_with_fee = amount_in * 997;
            (amount_in_with_fee * reserve_a) / ((reserve_b * 1000) + amount_in_with_fee)
        }
    }

    pub fn get_guardians(env: Env) -> Vec<Address> {
        env.storage().instance().get(&DataKey::Guardians).unwrap_or(Vec::new(&env))
    }

    pub fn get_recovery_status(env: Env) -> Option<RecoveryRequest> {
        env.storage().instance().get(&DataKey::RecoveryRequest)
    }
}
