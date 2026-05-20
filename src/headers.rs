//! HTTP header manipulation for anti-detection

use crate::fingerprint::Fingerprint;

/// Applies fingerprint headers to a request
pub fn apply_fingerprint_headers(headers: &mut std::collections::HashMap<String, String>, fp: &Fingerprint) {
    // Accept-Language with variations
    headers.insert("Accept-Language".into(), fp.languages.join(", "));
    
    // Accept encoding - varies based on browser
    headers.insert("Accept-Encoding".into(), "gzip, deflate, br".into());
    
    // DNT (Do Not Track) - enabled looks more human
    headers.insert("DNT".into(), "1".into());
    
    // Connection keep-alive
    headers.insert("Connection".into(), "keep-alive".into());
    
    // Upgrade-Insecure-Requests
    headers.insert("Upgrade-Insecure-Requests".into(), "1".into());
}

/// Apply user agent header
pub fn apply_user_agent(headers: &mut std::collections::HashMap<String, String>, ua: &str) {
    headers.insert("User-Agent".into(), ua.to_string());
}

/// Build headers map for a request with fingerprint and UA
pub fn build_headers(ua: &str, fp: &Fingerprint) -> std::collections::HashMap<String, String> {
    let mut headers = std::collections::HashMap::new();
    apply_user_agent(&mut headers, ua);
    apply_fingerprint_headers(&mut headers, fp);
    headers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_headers_include_ua() {
        let fp = Fingerprint::default();
        let headers = build_headers("test-ua/1.0", &fp);
        assert_eq!(headers.get("User-Agent"), Some(&"test-ua/1.0".into()));
        assert!(headers.contains_key("Accept-Language"));
    }
}