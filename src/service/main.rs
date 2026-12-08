// SPDX-FileCopyrightText: 2026 Greenbone AG
//
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use greenbone_feed_key::service::{app::App, cli::Cli};
use gvm_auth::jwt::JwtDecodeSecret;

fn load_key(key_path: &Path) -> Result<Vec<u8>, String> {
    match std::fs::read(key_path) {
        Ok(key_data) => Ok(key_data),
        Err(e) => Err(format!("Error reading key from {:?}: {}", key_path, e)),
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::default();
    let secret = if let Some(s) = cli.jwt_secret.jwt_shared_secret {
        JwtDecodeSecret::from_shared_secret(&s)
            .map_err(|e| format!("Error loading shared JWT secret: {}", e))
    } else if let Some(rsa_key_path) = cli.jwt_secret.jwt_rsa_key {
        match load_key(&rsa_key_path) {
            Ok(key) => match JwtDecodeSecret::from_rsa_pem(&key) {
                Ok(secret) => Ok(secret),
                Err(e) => Err(format!(
                    "Error loading RSA JWT key from {:?}: {}",
                    rsa_key_path, e
                )),
            },
            Err(e) => Err(e),
        }
    } else if let Some(ecdsa_key_path) = cli.jwt_secret.jwt_ecdsa_key {
        match load_key(&ecdsa_key_path) {
            Ok(key) => match JwtDecodeSecret::from_ec_pem(&key) {
                Ok(secret) => Ok(secret),
                Err(e) => Err(format!(
                    "Error loading ECDSA JWT key from {:?}: {}",
                    ecdsa_key_path, e
                )),
            },
            Err(e) => Err(e),
        }
    } else {
        Err("Error: No JWT secret provided".to_string())
    };
    let secret = match secret {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };
    let app = App::new(
        &cli.feed_key_path,
        cli.upload_limit,
        &secret,
        cli.enable_api_doc,
    );
    app.init_tracing(&cli.log);
    let result = app
        .serve(
            &cli.server,
            cli.port,
            cli.tls_server_cert.as_deref(),
            cli.tls_server_key.as_deref(),
            cli.tls_client_certs.as_deref(),
        )
        .await;
    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
