#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short};

// Structure to track remittance transaction details
#[contracttype]
#[derive(Clone)]
pub struct RemittanceRecord {
    pub txn_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub amount: i128,
    pub currency: Symbol,
    pub timestamp: u64,
    pub status: Symbol, // PENDING, COMPLETED, FAILED
}

// Structure to track platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_transactions: u64,
    pub completed_transactions: u64,
    pub total_volume: i128,
}

// For storing transaction count
const TXN_COUNT: Symbol = symbol_short!("TXN_CNT");
// For storing platform statistics
const STATS: Symbol = symbol_short!("STATS");

// Mapping transaction ID to RemittanceRecord
#[contracttype]
pub enum RemittanceBook {
    Transaction(u64)
}

#[contract]
pub struct RemittanceContract;

#[contractimpl]
impl RemittanceContract {
    
    // Initialize a new remittance transaction
    pub fn initiate_remittance(
        env: Env,
        sender: Address,
        recipient: Address,
        amount: i128,
        currency: Symbol,
    ) -> u64 {
        // Verify sender authorization
        sender.require_auth();
        
        // Validate amount is positive
        if amount <= 0 {
            log!(&env, "Invalid amount. Amount must be positive.");
            panic!("Invalid amount");
        }
        
        // Get and increment transaction counter
        let mut txn_count: u64 = env.storage().instance().get(&TXN_COUNT).unwrap_or(0);
        txn_count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create remittance record
        let record = RemittanceRecord {
            txn_id: txn_count,
            sender: sender.clone(),
            recipient: recipient.clone(),
            amount,
            currency: currency.clone(),
            timestamp,
            status: symbol_short!("PENDING"),
        };
        
        // Store the transaction
        env.storage().instance().set(&RemittanceBook::Transaction(txn_count), &record);
        env.storage().instance().set(&TXN_COUNT, &txn_count);
        
        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_transactions += 1;
        stats.total_volume += amount;
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(7000, 7000);
        
        log!(&env, "Remittance initiated with Transaction ID: {}", txn_count);
        txn_count
    }
    
    // Complete a remittance transaction (called by platform admin/validator)
    pub fn complete_remittance(env: Env, txn_id: u64) {
        // Retrieve transaction record
        let mut record = Self::get_transaction(env.clone(), txn_id);
        
        // Validate transaction exists and is pending
        if record.txn_id == 0 {
            log!(&env, "Transaction not found");
            panic!("Transaction not found");
        }
        
        if record.status != symbol_short!("PENDING") {
            log!(&env, "Transaction is not in PENDING status");
            panic!("Transaction already processed");
        }
        
        // Update status to completed
        record.status = symbol_short!("COMPLETE");
        env.storage().instance().set(&RemittanceBook::Transaction(txn_id), &record);
        
        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.completed_transactions += 1;
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(7000, 7000);
        
        log!(&env, "Transaction ID: {} completed successfully", txn_id);
    }
    
    // View specific transaction details
    pub fn get_transaction(env: Env, txn_id: u64) -> RemittanceRecord {
        let key = RemittanceBook::Transaction(txn_id);
        
        env.storage().instance().get(&key).unwrap_or(RemittanceRecord {
            txn_id: 0,
            sender: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            recipient: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            currency: symbol_short!("NONE"),
            timestamp: 0,
            status: symbol_short!("NOTFOUND"),
        })
    }
    
    // View platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage().instance().get(&STATS).unwrap_or(PlatformStats {
            total_transactions: 0,
            completed_transactions: 0,
            total_volume: 0,
        })
    }
}