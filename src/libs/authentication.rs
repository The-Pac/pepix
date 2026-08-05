use argon2::password_hash::SaltString;
use argon2::{Algorithm, Argon2, Params, PasswordHasher, Version};
use argon2::password_hash::rand_core::OsRng;
use leptos::serde_json::{json, Value};
use tracing::{error, info}; 
use crate::models::authentication::Credentials;

const ALGORITHM: Algorithm = Algorithm::Argon2id;
const VERSION: Version = Version::V0x13;

pub async fn generate_password_hash(params: Credentials) -> Result<Value, ()> {
    let random_salt = SaltString::generate(&mut OsRng);

    let argon2 = Argon2::new(
        ALGORITHM,
        VERSION,
        Params::new(15_000, 3, 8, None).expect("Cannot build Argon2 params"),
    );

    info!("Generate a password and salt...");
    match argon2.hash_password(params.password.as_bytes(), &random_salt) {
        Ok(password_hashed) => {
            info!("Password generated for the user {} : \t\nhash : {}\t\nsalt : {}\t\nversion : {}\t\nparams : {}\t\nalgorithm : {}",
                params.username,
                password_hashed.hash.unwrap(),
                password_hashed.salt.unwrap(),
                password_hashed.version.unwrap(),
                password_hashed.params,
                password_hashed.algorithm,
            );
            let password_hashed_str = password_hashed.clone().to_string();
            Ok(json!({"password_hashed" : password_hashed_str}))
        }
        Err(error) => {
            error!("{}", error);
            Err(())
        }
    }
}
