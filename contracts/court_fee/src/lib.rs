#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Symbol};

/// Fee-state machine codes returned by [`CourtFee::get_fee_status`].
const STATUS_UNPAID: u32 = 0;
const STATUS_PAID: u32 = 1;
const STATUS_WAIVED: u32 = 2;
const STATUS_FILED: u32 = 3;

/// Storage keys used by the contract. The single admin is stored in
/// instance storage; the per-case-type fee schedule and per-case-id
/// state are stored in instance-scoped maps.
#[contracttype]
pub enum DataKey {
    /// The court administrator authorized to manage fees, waivers, and filings.
    Admin,
    /// `Map<Symbol, u32>` — case type → filing fee (in stroops).
    Fees,
    /// `Map<u64, u32>` — case id → current status code.
    Statuses,
    /// `Map<u64, u32>` — case id → amount recorded against the case.
    PaidAmounts,
    /// `Map<u64, Symbol>` — case id → case type used when the fee was paid.
    CaseTypes,
}

/// Court filing-fee tracker.
///
/// A single court admin publishes a fee for each case type. Filers
/// record payment of those fees against a case id, the admin can
/// grant waivers, and once a fee is paid or waived the court marks
/// the case filed. No real asset transfer is performed — payments
/// are recorded on-chain as state transitions only.
#[contract]
pub struct CourtFee;

#[contractimpl]
impl CourtFee {
    /// Initialize the contract by designating the court administrator.
    /// Must be called exactly once after deployment.
    pub fn init(env: Env, admin: Address) {
        admin.require_auth();
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Set or update the filing fee (in stroops) for a given case type.
    /// Only the designated court admin can call this.
    pub fn set_fee(env: Env, admin: Address, case_type: Symbol, amount: u32) {
        Self::require_admin(&env, &admin);
        admin.require_auth();

        let mut fees: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&DataKey::Fees)
            .unwrap_or_else(|| Map::new(&env));
        fees.set(case_type, amount);
        env.storage().instance().set(&DataKey::Fees, &fees);
    }

    /// Record that the filer has paid the filing fee for a given case.
    /// The case must be currently unpaid and the fee must be configured
    /// for the supplied case type. Returns the amount recorded.
    pub fn pay_fee(env: Env, filer: Address, case_id: u64, case_type: Symbol) -> u32 {
        filer.require_auth();

        let fees: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&DataKey::Fees)
            .unwrap_or_else(|| Map::new(&env));
        let amount = fees.get(case_type.clone()).unwrap_or(0u32);
        if amount == 0 {
            panic!("fee not set for this case type");
        }

        let mut statuses: Map<u64, u32> = env
            .storage()
            .instance()
            .get(&DataKey::Statuses)
            .unwrap_or_else(|| Map::new(&env));
        let current = statuses.get(case_id).unwrap_or(STATUS_UNPAID);
        if current == STATUS_PAID {
            panic!("fee already paid");
        }
        if current == STATUS_WAIVED {
            panic!("fee already waived");
        }
        if current == STATUS_FILED {
            panic!("case already filed");
        }
        statuses.set(case_id, STATUS_PAID);
        env.storage().instance().set(&DataKey::Statuses, &statuses);

        let mut paid: Map<u64, u32> = env
            .storage()
            .instance()
            .get(&DataKey::PaidAmounts)
            .unwrap_or_else(|| Map::new(&env));
        paid.set(case_id, amount);
        env.storage().instance().set(&DataKey::PaidAmounts, &paid);

        let mut types: Map<u64, Symbol> = env
            .storage()
            .instance()
            .get(&DataKey::CaseTypes)
            .unwrap_or_else(|| Map::new(&env));
        types.set(case_id, case_type);
        env.storage().instance().set(&DataKey::CaseTypes, &types);

        amount
    }

    /// Grant a fee waiver for a case on behalf of the filer. Only the
    /// court admin can call this. Emits a `waived` event tagging the
    /// filer, the case id, and the supplied reason symbol.
    pub fn waive_fee(
        env: Env,
        admin: Address,
        filer: Address,
        case_id: u64,
        reason: Symbol,
    ) {
        Self::require_admin(&env, &admin);
        admin.require_auth();

        let mut statuses: Map<u64, u32> = env
            .storage()
            .instance()
            .get(&DataKey::Statuses)
            .unwrap_or_else(|| Map::new(&env));
        let current = statuses.get(case_id).unwrap_or(STATUS_UNPAID);
        if current == STATUS_WAIVED {
            panic!("fee already waived");
        }
        if current == STATUS_FILED {
            panic!("case already filed");
        }
        statuses.set(case_id, STATUS_WAIVED);
        env.storage().instance().set(&DataKey::Statuses, &statuses);

        let mut paid: Map<u64, u32> = env
            .storage()
            .instance()
            .get(&DataKey::PaidAmounts)
            .unwrap_or_else(|| Map::new(&env));
        paid.set(case_id, 0u32);
        env.storage().instance().set(&DataKey::PaidAmounts, &paid);

        env.events()
            .publish((Symbol::new(&env, "waived"), filer, case_id), reason);
    }

    /// Mark a case as officially filed by the court. The fee must
    /// already be paid or waived. Only the court admin can call this.
    pub fn mark_filed(env: Env, admin: Address, case_id: u64) {
        Self::require_admin(&env, &admin);
        admin.require_auth();

        let mut statuses: Map<u64, u32> = env
            .storage()
            .instance()
            .get(&DataKey::Statuses)
            .unwrap_or_else(|| Map::new(&env));
        let current = statuses.get(case_id).unwrap_or(STATUS_UNPAID);
        if current != STATUS_PAID && current != STATUS_WAIVED {
            panic!("fee not paid or waived");
        }
        statuses.set(case_id, STATUS_FILED);
        env.storage().instance().set(&DataKey::Statuses, &statuses);
    }

    /// Return the fee status for a case id.
    /// `0` = unpaid, `1` = paid, `2` = waived, `3` = filed.
    pub fn get_fee_status(env: Env, case_id: u64) -> u32 {
        let statuses: Map<u64, u32> = env
            .storage()
            .instance()
            .get(&DataKey::Statuses)
            .unwrap_or_else(|| Map::new(&env));
        statuses.get(case_id).unwrap_or(STATUS_UNPAID)
    }

    /// Return the filing fee (in stroops) configured for the given case
    /// type, or `0` if no fee has been set yet.
    pub fn get_fee_amount(env: Env, case_type: Symbol) -> u32 {
        let fees: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&DataKey::Fees)
            .unwrap_or_else(|| Map::new(&env));
        fees.get(case_type).unwrap_or(0u32)
    }

    // --- Internal helpers -------------------------------------------------

    /// Verify that the supplied address matches the stored court admin.
    /// Must be called before any privileged operation.
    fn require_admin(env: &Env, admin: &Address) {
        let stored: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("contract not initialized");
        if stored != *admin {
            panic!("not authorized");
        }
    }
}
