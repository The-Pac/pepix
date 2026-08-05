use bitcode::{Decode, Encode};
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug, Encode, Decode, Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}
