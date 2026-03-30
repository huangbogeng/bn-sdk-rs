use ureq::{Agent, AgentBuilder};
use serde::Deserialize;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use anyhow::{Result, Context};
use std::env;
use crate::signer::Signer;

#[derive(Debug, Clone)]
pub struct RestClient {
    agent: Agent,
    base_url: String,
    api_key: String,
    secret_key: String,
}

impl RestClient {
    pub fn new(base_url: &str, api_key: &str, secret_key: &str) -> Self {
        // Configure Proxy
        let mut builder = AgentBuilder::new()
            .timeout(Duration::from_secs(10));

        if let Ok(proxy) = env::var("ALL_PROXY") {
            // ureq supports socks5 proxy via feature "socks-proxy"
            if let Ok(proxy_obj) = ureq::Proxy::new(&proxy) {
                 builder = builder.proxy(proxy_obj);
            } else {
                eprintln!("Invalid proxy URL in ALL_PROXY: {}", proxy);
            }
        }

        RestClient {
            agent: builder.build(),
            base_url: base_url.to_string(),
            api_key: api_key.to_string(),
            secret_key: secret_key.to_string(),
        }
    }

    // Helper to build URL with query params and signature
    fn build_url(&self, endpoint: &str, mut params: Vec<(String, String)>, signed: bool) -> String {
        let url = format!("{}{}", self.base_url, endpoint);

        if signed {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis()
                .to_string();
            params.push(("timestamp".to_string(), timestamp));
        }

        if params.is_empty() {
            return url;
        }

        // Encode params using url::form_urlencoded to ensure correct encoding (e.g. spaces to + or %20)
        // This query string will be used for both signing AND the actual request, ensuring consistency.
        let query_string = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params.iter())
            .finish();

        if signed {
            let signature = Signer::sign(&self.secret_key, &query_string);
            format!("{}?{}&signature={}", url, query_string, signature)
        } else {
            format!("{}?{}", url, query_string)
        }
    }

    // Generic GET request
    pub fn get<T: for<'de> Deserialize<'de>>(&self, endpoint: &str, params: Vec<(String, String)>, signed: bool) -> Result<T> {
        let url = self.build_url(endpoint, params, signed);
        
        let mut req = self.agent.get(&url);
        // Add API Key header if signed or user data
        if signed || !self.api_key.is_empty() {
             req = req.set("X-MBX-APIKEY", &self.api_key);
        }
        
        let resp = req.call().context("REST GET request failed")?;
        let json: T = resp.into_json()?;
        Ok(json)
    }
    
    // Generic POST request
    pub fn post<T: for<'de> Deserialize<'de>>(&self, endpoint: &str, params: Vec<(String, String)>, signed: bool) -> Result<T> {
        let url = self.build_url(endpoint, params, signed);

        let mut req = self.agent.post(&url);
        if signed || !self.api_key.is_empty() {
             req = req.set("X-MBX-APIKEY", &self.api_key);
        }

        // Empty body call, params are in query string
        let resp = req.call().context("REST POST request failed")?;
        let json: T = resp.into_json()?;
        Ok(json)
    }

    // Generic DELETE request
    pub fn delete<T: for<'de> Deserialize<'de>>(&self, endpoint: &str, params: Vec<(String, String)>, signed: bool) -> Result<T> {
        let url = self.build_url(endpoint, params, signed);
        
        let mut req = self.agent.delete(&url);
        if signed || !self.api_key.is_empty() {
             req = req.set("X-MBX-APIKEY", &self.api_key);
        }

        let resp = req.call().context("REST DELETE request failed")?;
        let json: T = resp.into_json()?;
        Ok(json)
    }
}
