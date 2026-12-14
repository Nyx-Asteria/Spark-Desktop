use reqwest::{Client, RequestBuilder, Url};
use reqwest::header::{HeaderValue, AUTHORIZATION};

/// Only GitHub's API origin may receive a credential. No default auth header:
/// the same client may fetch public raw artwork or follow a signed download.
fn api_origin(url: &Url) -> bool {
    url.scheme() == "https" && url.host_str() == Some("api.github.com")
        && url.port().is_none() && url.username().is_empty() && url.password().is_none()
}

pub(crate) fn api_get(client: &Client, url: Url, token: Option<&str>) -> Result<RequestBuilder, String> {
    let allowed = api_origin(&url);
    let mut request = client.get(url);
    if let Some(token) = token {
        if !allowed { return Err("Refusing credentials outside GitHub API".into()); }
        if token.is_empty() || token.len() > 1024 || token.bytes().any(|b| !b.is_ascii_graphic()) {
            return Err("Invalid GitHub credential".into());
        }
        let mut header = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| "Invalid GitHub credential")?;
        header.set_sensitive(true);
        request = request.header(AUTHORIZATION, header);
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authorization_is_origin_bound_and_sensitive() {
        let c = Client::new();
        let r = api_get(&c, Url::parse("https://api.github.com/user").unwrap(), Some("test-token"))
            .unwrap().build().unwrap();
        assert!(r.headers()[AUTHORIZATION].is_sensitive());
        assert_eq!(r.headers()[AUTHORIZATION], "Bearer test-token");
        for url in ["http://api.github.com/user", "https://api.github.com.evil/user",
            "https://raw.githubusercontent.com/a/b/main/file", "https://api.github.com:8443/user",
            "https://user@api.github.com/user", "https://github.com/a/b/releases"] {
            assert!(api_get(&c, Url::parse(url).unwrap(), Some("test-token")).is_err());
        }
        let anonymous = api_get(&c, Url::parse("https://api.github.com/user").unwrap(), None)
            .unwrap().build().unwrap();
        assert!(!anonymous.headers().contains_key(AUTHORIZATION));
        assert!(api_get(&c, Url::parse("https://api.github.com/user").unwrap(), Some("bad\nheader")).is_err());
    }
}
