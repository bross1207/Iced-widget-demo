//! Passes the iced version from Cargo.lock to the program, so the header can
//! say which iced this was built with.

use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");

    let lock = fs::read_to_string("Cargo.lock").unwrap_or_default();
    let mut lines = lock.lines();
    let mut version = "unknown".to_owned();

    while let Some(line) = lines.next() {
        if line.trim() == "name = \"iced\"" {
            if let Some(found) = lines
                .next()
                .and_then(|next| next.trim().strip_prefix("version = "))
            {
                version = found.trim_matches('"').to_owned();
            }
            break;
        }
    }

    println!("cargo:rustc-env=ICED_VERSION={version}");
}
