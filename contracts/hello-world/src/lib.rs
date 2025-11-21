#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store digital contract details
#[contracttype]
#[derive(Clone)]
pub struct Contract {
    pub contract_id: u64,
    pub title: String,
    pub description: String,
    pub party_a: Address,
    pub party_b: Address,
    pub created_at: u64,
    pub signed_by_a: bool,
    pub signed_by_b: bool,
    pub is_active: bool,
}

// Enum for mapping contract ID to contract data
#[contracttype]
pub enum ContractBook {
    Contract(u64)
}

// Symbol for tracking total contract count
const CONTRACT_COUNT: Symbol = symbol_short!("C_COUNT");

#[contract]
pub struct DigitalContractHub;

#[contractimpl]
impl DigitalContractHub {
    
    /// Creates a new digital contract between two parties
    pub fn create_contract(
        env: Env, 
        title: String, 
        description: String, 
        party_a: Address,
        party_b: Address
    ) -> u64 {
        // Authenticate the caller as party_a
        party_a.require_auth();
        
        // Get current contract count and increment
        let mut count: u64 = env.storage().instance().get(&CONTRACT_COUNT).unwrap_or(0);
        count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create new contract instance
        let new_contract = Contract {
            contract_id: count,
            title,
            description,
            party_a,
            party_b,
            created_at: timestamp,
            signed_by_a: true, // Creator automatically signs
            signed_by_b: false,
            is_active: true,
        };
        
        // Store contract data
        env.storage().instance().set(&ContractBook::Contract(count), &new_contract);
        env.storage().instance().set(&CONTRACT_COUNT, &count);
        
        // Extend TTL for storage
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Contract created with ID: {}", count);
        count
    }
    
    /// Allows party B to sign the contract
    pub fn sign_contract(env: Env, contract_id: u64, signer: Address) {
        // Authenticate the signer
        signer.require_auth();
        
        // Retrieve contract data
        let mut contract = Self::view_contract(env.clone(), contract_id);
        
        // Verify contract exists and is active
        if contract.contract_id == 0 {
            log!(&env, "Contract not found");
            panic!("Contract not found");
        }
        
        if !contract.is_active {
            log!(&env, "Contract is not active");
            panic!("Contract is not active");
        }
        
        // Check if signer is party B and hasn't signed yet
        if signer == contract.party_b && !contract.signed_by_b {
            contract.signed_by_b = true;
            
            // Store updated contract
            env.storage().instance().set(&ContractBook::Contract(contract_id), &contract);
            env.storage().instance().extend_ttl(5000, 5000);
            
            log!(&env, "Contract {} signed by Party B", contract_id);
        } else {
            log!(&env, "Unauthorized signer or already signed");
            panic!("Unauthorized signer or already signed");
        }
    }
    
    /// Terminates an active contract (can be called by either party)
    pub fn terminate_contract(env: Env, contract_id: u64, caller: Address) {
        // Authenticate the caller
        caller.require_auth();
        
        // Retrieve contract data
        let mut contract = Self::view_contract(env.clone(), contract_id);
        
        // Verify contract exists and is active
        if contract.contract_id == 0 {
            log!(&env, "Contract not found");
            panic!("Contract not found");
        }
        
        if !contract.is_active {
            log!(&env, "Contract already terminated");
            panic!("Contract already terminated");
        }
        
        // Check if caller is one of the parties
        if caller == contract.party_a || caller == contract.party_b {
            contract.is_active = false;
            
            // Store updated contract
            env.storage().instance().set(&ContractBook::Contract(contract_id), &contract);
            env.storage().instance().extend_ttl(5000, 5000);
            
            log!(&env, "Contract {} has been terminated", contract_id);
        } else {
            log!(&env, "Unauthorized: Only contract parties can terminate");
            panic!("Unauthorized: Only contract parties can terminate");
        }
    }
    
    /// Views contract details by contract ID
    pub fn view_contract(env: Env, contract_id: u64) -> Contract {
        let key = ContractBook::Contract(contract_id);
        
        env.storage().instance().get(&key).unwrap_or(Contract {
            contract_id: 0,
            title: String::from_str(&env, "Not_Found"),
            description: String::from_str(&env, "Not_Found"),
            party_a: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            party_b: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            created_at: 0,
            signed_by_a: false,
            signed_by_b: false,
            is_active: false,
        })
    }
}