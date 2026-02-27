// Generated API client from openapi.yaml via progenitor.
include!(concat!(env!("OUT_DIR"), "/codegen.rs"));

use secrecy::{ExposeSecret, SecretString};

const BASE_URL: &str = "https://api.parcel.app/external";
const API_KEY_HEADER: &str = "api-key";

/// Extracts a user-friendly error message from an API error response.
pub fn friendly_error_message(error: &progenitor_client::Error<types::ErrorResponse>) -> String {
    match error {
        progenitor_client::Error::ErrorResponse(response) => response
            .error_message
            .clone()
            .unwrap_or_else(|| format!("Request failed with status {}.", response.status())),
        progenitor_client::Error::CommunicationError(_) => {
            "Unable to reach the server. Please check your internet connection.".to_string()
        }
        other => other.to_string(),
    }
}

/// Creates a [`Client`] configured with the given API key.
///
/// # Errors
///
/// Returns an error if the API key contains invalid header characters or if
/// constructing the HTTP client fails.
pub fn create_client(api_key: SecretString) -> Result<Client, Box<dyn std::error::Error>> {
    let mut default_headers = reqwest::header::HeaderMap::new();
    default_headers.insert(
        reqwest::header::HeaderName::from_static(API_KEY_HEADER),
        reqwest::header::HeaderValue::from_str(api_key.expose_secret())?,
    );

    let http_client = reqwest::Client::builder()
        .default_headers(default_headers)
        .build()?;

    Ok(Client::new_with_client(BASE_URL, http_client))
}
