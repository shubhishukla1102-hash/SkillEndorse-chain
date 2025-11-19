#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, log, Address, Env, String, Vec};

// Structure to store an endorsement
#[contracttype]
#[derive(Clone)]
pub struct Endorsement {
    pub endorser: Address, // Address of the person giving endorsement
    pub skill: String,     // Skill being endorsed
    pub message: String,   // Endorsement message
    pub timestamp: u64,    // Time of endorsement
}

// Structure to store a professional profile
#[contracttype]
#[derive(Clone)]
pub struct Profile {
    pub owner: Address,         // Profile owner's address
    pub name: String,           // Professional's name
    pub title: String,          // Professional title (e.g., "Software Engineer")
    pub endorsement_count: u64, // Total endorsements received
}

// Mapping profile owner to their profile data
#[contracttype]
pub enum ProfileBook {
    Profile(Address),
}

// Mapping to store endorsements (owner_address, endorsement_index)
#[contracttype]
pub enum EndorsementBook {
    Endorsement(Address, u64),
}

#[contract]
pub struct SkillEndorseContract;

#[contractimpl]
impl SkillEndorseContract {
    // Function to create or update a professional profile
    pub fn create_profile(env: Env, owner: Address, name: String, title: String) {
        owner.require_auth(); // Ensure only the owner can create their profile

        let profile = Profile {
            owner: owner.clone(),
            name,
            title,
            endorsement_count: 0,
        };

        env.storage()
            .instance()
            .set(&ProfileBook::Profile(owner.clone()), &profile);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Profile created for: {}", owner);
    }

    // Function to endorse a professional's skill
    pub fn endorse_skill(
        env: Env,
        endorser: Address,
        profile_owner: Address,
        skill: String,
        message: String,
    ) {
        endorser.require_auth(); // Ensure endorser authorizes this action

        // Get the profile to update endorsement count
        let mut profile: Profile = env
            .storage()
            .instance()
            .get(&ProfileBook::Profile(profile_owner.clone()))
            .expect("Profile not found");

        let timestamp = env.ledger().timestamp();

        let endorsement = Endorsement {
            endorser: endorser.clone(),
            skill,
            message,
            timestamp,
        };

        // Store the endorsement
        let endorsement_key =
            EndorsementBook::Endorsement(profile_owner.clone(), profile.endorsement_count);
        env.storage().instance().set(&endorsement_key, &endorsement);

        // Update endorsement count
        profile.endorsement_count += 1;
        env.storage()
            .instance()
            .set(&ProfileBook::Profile(profile_owner.clone()), &profile);

        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Endorsement added by {} for {}",
            endorser,
            profile_owner
        );
    }

    // Function to view a professional's profile
    pub fn view_profile(env: Env, owner: Address) -> Profile {
        env.storage()
            .instance()
            .get(&ProfileBook::Profile(owner.clone()))
            .unwrap_or(Profile {
                owner: owner.clone(),
                name: String::from_str(&env, "Not_Found"),
                title: String::from_str(&env, "Not_Found"),
                endorsement_count: 0,
            })
    }

    // Function to view a specific endorsement
    pub fn view_endorsement(env: Env, profile_owner: Address, index: u64) -> Endorsement {
        let key = EndorsementBook::Endorsement(profile_owner.clone(), index);

        env.storage().instance().get(&key).unwrap_or(Endorsement {
            endorser: profile_owner.clone(),
            skill: String::from_str(&env, "Not_Found"),
            message: String::from_str(&env, "Not_Found"),
            timestamp: 0,
        })
    }
}
