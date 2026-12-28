pub fn clean_secret(secret: &str) -> String {
    secret
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase()
}

pub fn validate_secret(cleaned_secret: &str) -> Result<Vec<u8>, String> {
    if cleaned_secret.is_empty() {
        return Err("Secret cannot be empty".to_string());
    }

    base32::RFC4648
        .decode(cleaned_secret)
        .map_err(|e| format!("Invalid base32 secret: {e}"))
}
