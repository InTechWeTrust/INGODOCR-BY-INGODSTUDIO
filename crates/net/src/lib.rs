// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The one place INGODOCR makes an HTTPS client (language packs, GODO's ChatGPT brain, the local brain).
//!
//! On Windows rustls asks the system to check certificates (rustls-platform-verifier). On Android that verifier
//! needs Java-side set-up the app does not have, so there the client trusts exactly the phone's own certificate
//! authorities, read from the system store (`/apex/com.android.conscrypt/cacerts` on Android 14 and newer,
//! `/system/etc/security/cacerts` before).

use reqwest::blocking::ClientBuilder;

/// A client builder that says it is INGODOCR and checks certificates as above; callers add their timeouts.
pub fn client() -> ClientBuilder {
    let builder = reqwest::blocking::Client::builder().user_agent(concat!("INGODOCR/", env!("CARGO_PKG_VERSION")));
    #[cfg(target_os = "android")]
    let builder = builder.tls_certs_only(android::roots());
    builder
}

#[cfg(target_os = "android")]
mod android {
    const STORES: [&str; 2] = ["/apex/com.android.conscrypt/cacerts", "/system/etc/security/cacerts"];

    /// The phone's certificate authorities (each file is one PEM certificate with a text summary before it).
    pub fn roots() -> Vec<reqwest::Certificate> {
        for dir in STORES {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            let roots: Vec<reqwest::Certificate> = entries
                .flatten()
                .filter_map(|e| std::fs::read(e.path()).ok())
                .filter_map(|pem| reqwest::Certificate::from_pem(&pem).ok())
                .collect();
            if !roots.is_empty() {
                return roots;
            }
        }
        Vec::new()
    }
}
