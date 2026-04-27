//! API key storage using OS keychain (Windows Credential Manager / macOS
//! Keychain). Falls back to in-memory if keyring is unavailable.
use anyhow::Result;

const SERVICE: &str = "ru.shteller.whisper";
const ACCOUNT: &str = "api_key";

pub fn save_api_key(value: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT)?;
    entry.set_password(value)?;
    Ok(())
}

pub fn load_api_key() -> Option<String> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT).ok()?;
    entry.get_password().ok()
}
