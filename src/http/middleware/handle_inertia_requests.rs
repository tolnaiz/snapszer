use laravel::config::broadcasting::ConnectionConfig;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            reverb => reverb_client(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// Where the browser connects to Reverb, or `None` when the app doesn't broadcast to Reverb.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ReverbClient {
    pub key: String,
    pub host: String,
    pub port: u16,
    pub scheme: String,
}

// Read at runtime rather than baked into the Vite build, because hosts like Laravel Cloud
// inject REVERB_* into the running app but not into the frontend build...
pub fn reverb_client() -> Option<ReverbClient> {
    let broadcasting = &laravel::config().broadcasting;
    let ConnectionConfig::Reverb(reverb) = broadcasting.connections.get(&broadcasting.default)? else {
        return None;
    };
    if reverb.key.is_empty() {
        return None;
    }

    let (scheme, authority) = reverb.endpoint.split_once("://")?;
    let (host, port) = authority.rsplit_once(':')?;

    Some(ReverbClient {
        key: reverb.key.clone(),
        host: host.trim_start_matches('[').trim_end_matches(']').to_owned(),
        port: port.parse().ok()?,
        scheme: scheme.to_owned(),
    })
}
