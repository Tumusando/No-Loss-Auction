#![no_std]

use soroban_sdk::{
    contract,
    contractimpl,
    contracttype,
    Address,
    Env,
    String,
};

#[contract]
pub struct AuctionContract;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Auction,
    Refund(Address),
}

#[contracttype]
#[derive(Clone)]
pub struct Auction {
    pub owner: Address,
    pub item_name: String,
    pub highest_bid: i128,
    pub highest_bidder: Address,
    pub active: bool,
    pub bid_count: u32,
    pub deadline: u64,
}

#[contractimpl]
impl AuctionContract {

    pub fn create_auction(
        env: Env,
        owner: Address,
        item_name: String,
        deadline: u64,
    ) {

        owner.require_auth();

        let auction = Auction {
            owner: owner.clone(),
            item_name,
            highest_bid: 0,
            highest_bidder: owner.clone(),
            active: true,
            bid_count: 0,
            deadline,
        };

        env.storage()
            .instance()
            .set(&DataKey::Auction, &auction);
    }

    pub fn get_auction(env: Env) -> Auction {

        env.storage()
            .instance()
            .get(&DataKey::Auction)
            .unwrap()
    }

    pub fn place_bid(
        env: Env,
        bidder: Address,
        amount: i128,
    ) {

        bidder.require_auth();

        let mut auction: Auction = env
            .storage()
            .instance()
            .get(&DataKey::Auction)
            .unwrap();

        if !auction.active {
            panic!("Auction is closed");
        }

        if amount <= auction.highest_bid {
            panic!("Bid too low");
        }

        // Save refund for previous highest bidder
        if auction.bid_count > 0 {

            let refund_key =
                DataKey::Refund(
                    auction.highest_bidder.clone()
                );

            env.storage()
                .persistent()
                .set(
                    &refund_key,
                    &auction.highest_bid,
                );
        }

        auction.highest_bid = amount;
        auction.highest_bidder = bidder;
        auction.bid_count += 1;

        env.storage()
            .instance()
            .set(&DataKey::Auction, &auction);
    }

    pub fn claim_refund(
        env: Env,
        user: Address,
    ) -> i128 {

        user.require_auth();

        let refund_key =
            DataKey::Refund(user.clone());

        let amount: i128 = env
            .storage()
            .persistent()
            .get(&refund_key)
            .unwrap_or(0);

        if amount <= 0 {
            panic!("No refund available");
        }

        env.storage()
            .persistent()
            .remove(&refund_key);

        amount
    }

    pub fn cancel_auction(
        env: Env,
        owner: Address,
    ) {

        owner.require_auth();

        let mut auction: Auction = env
            .storage()
            .instance()
            .get(&DataKey::Auction)
            .unwrap();

        if auction.owner != owner {
            panic!("Not auction owner");
        }

        if auction.bid_count > 0 {
            panic!("Cannot cancel auction with bids");
        }

        auction.active = false;

        env.storage()
            .instance()
            .set(&DataKey::Auction, &auction);
    }

    pub fn finalize_auction(env: Env) {

        let mut auction: Auction = env
            .storage()
            .instance()
            .get(&DataKey::Auction)
            .unwrap();

        let current_time =
            env.ledger().timestamp();

        if current_time < auction.deadline {
            panic!("Auction deadline not reached");
        }

        if !auction.active {
            panic!("Auction already closed");
        }

        auction.active = false;

        env.storage()
            .instance()
            .set(&DataKey::Auction, &auction);
    }
}