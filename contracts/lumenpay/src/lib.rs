#![no_std]
use soroban_sdk::{contract, contractimpl, token, Address, Env};

#[contract]
pub struct LumenPayContract;

#[contractimpl]
impl LumenPayContract {
    /// Transfer `amount` of `token` from `from` to `to`.
    pub fn pay(env: Env, token: Address, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let client = token::Client::new(&env, &token);
        client.transfer(&from, &to, &amount);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    #[test]
    fn test_pay() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(LumenPayContract, ());
        let client = LumenPayContractClient::new(&env, &contract_id);

        let token_admin = Address::generate(&env);
        let from = Address::generate(&env);
        let to = Address::generate(&env);

        let token_id = env.register_stellar_asset_contract_v2(token_admin.clone()).address();
        let token_client = soroban_sdk::token::StellarAssetClient::new(&env, &token_id);
        token_client.mint(&from, &1000);

        client.pay(&token_id, &from, &to, &500);

        let balance_client = soroban_sdk::token::Client::new(&env, &token_id);
        assert_eq!(balance_client.balance(&to), 500);
    }
}
