pub mod upscale_sql;

use pepix::libs::authentication::generate_password_hash;
use pepix::models::authentication::Credentials;
use std::env;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    tracing_subscriber::fmt::init();

    if args.len() != 3 {
        eprintln!("Usage: {} <username> <password>", args[0]);
        return ExitCode::FAILURE;
    }

    let credentials = Credentials {
        username: args[1].clone(),
        password: args[2].clone(),
    };

    match generate_password_hash(credentials).await {
        Ok(value) => {
            println!("{}", value);
            ExitCode::SUCCESS
        }
        Err(()) => {
            eprintln!("Échec de la génération du hash");
            ExitCode::FAILURE
        }
    }
}