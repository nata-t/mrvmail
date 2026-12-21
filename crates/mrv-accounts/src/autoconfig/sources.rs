//! The three places a published config can come from
//! (`FetchConfig.sys.mjs`): the provider, the ISPDB, and the MX host's
//! provider or ISPDB entry.

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use mrv_net::dns::{best_mx_host, next_subdomain, registrable_domain};
use mrv_net::{FetchOptions, MxResolver, Url};

use super::options::{ISPDB_TIMEOUT, IspOptions};
use super::{Autoconfig, AutoconfigError, first_successful, parse_client_config, sanitize};
use crate::model::{AccountConfig, ConfigSource};

type Lookup<'a> = BoxFuture<'a, Result<AccountConfig, AutoconfigError>>;

// ANCHOR: from_isp
/// Asks the provider itself (`fetchConfigFromISP`), all URLs at once, the
/// first in this list that answers with a valid file winning:
/// `https://autoconfig.<domain>/mail/config-v1.1.xml`, then
/// `https://<domain>/.well-known/autoconfig/mail/config-v1.1.xml`, then the
/// same two over http. With `send_email_address`, each URL carries
/// `?emailaddress=<email>` so the provider can answer per user.
///
/// # Errors
///
/// [`AutoconfigError::NotFound`] with each URL's error.
pub async fn from_isp<R: MxResolver>(
    cx: &Autoconfig<R>,
    domain: &str,
    email: &str,
    isp: IspOptions,
) -> Result<AccountConfig, AutoconfigError> {
    let domain = sanitize::hostname(domain)?;
    let mut options = FetchOptions::default();
    if cx.options.send_email_address {
        options
            .query
            .push(("emailaddress".into(), email.to_owned()));
    }
    let options = &options;
    let fetches = isp_urls(&domain, isp)?
        .into_iter()
        .map(|url| {
            async move {
                let https = url.scheme() == "https";
                let body = cx.http.fetch(&url, options).await?;
                parse_client_config(&body.text, ConfigSource::Isp { https })
            }
            .boxed()
        })
        .collect();
    let (_, config) = first_successful(fetches)
        .await
        .map_err(AutoconfigError::NotFound)?;
    Ok(config)
}
// ANCHOR_END: from_isp

fn isp_urls(domain: &str, isp: IspOptions) -> Result<Vec<Url>, AutoconfigError> {
    let autoconfig = format!("autoconfig.{domain}/mail/config-v1.1.xml");
    let well_known = format!("{domain}/.well-known/autoconfig/mail/config-v1.1.xml");
    let mut paths = vec![autoconfig];
    if isp.use_well_known {
        paths.push(well_known);
    }
    let schemes: &[&str] = if isp.https_only {
        &["https"]
    } else {
        &["https", "http"]
    };
    schemes
        .iter()
        .flat_map(|scheme| paths.iter().map(move |path| format!("{scheme}://{path}")))
        .map(|url| Url::parse(&url).map_err(|_| AutoconfigError::InvalidHostname(domain.into())))
        .collect()
}

/// Asks the ISPDB (`fetchConfigFromDB`). Only the domain is sent.
///
/// # Errors
///
/// [`AutoconfigError::IspdbDisabled`] when `use_ispdb` is off, else the
/// fetch or parse error.
pub async fn from_ispdb<R: MxResolver>(
    cx: &Autoconfig<R>,
    domain: &str,
) -> Result<AccountConfig, AutoconfigError> {
    if !cx.options.use_ispdb {
        return Err(AutoconfigError::IspdbDisabled);
    }
    let url = ispdb_url(&cx.options.ispdb_url, &sanitize::hostname(domain)?)?;
    let options = FetchOptions {
        timeout: ISPDB_TIMEOUT,
        headers: vec![("Accept".into(), "application/xml,text/xml,*/*".into())],
        ..FetchOptions::default()
    };
    let body = cx.http.fetch(&url, &options).await?;
    parse_client_config(&body.text, ConfigSource::Ispdb)
}

/// The first `{{domain}}` is replaced; without one, the domain is appended.
fn ispdb_url(base: &str, domain: &str) -> Result<Url, AutoconfigError> {
    let url = if base.contains("{{domain}}") {
        base.replacen("{{domain}}", domain, 1)
    } else {
        format!("{base}{domain}")
    };
    Url::parse(&url).map_err(|_| AutoconfigError::InvalidHostname(url))
}

// ANCHOR: for_mx
/// Looks up the domain's MX host and asks the provider and the ISPDB about
/// the MX host's domain instead (`fetchConfigForMX`): a company on Google
/// Workspace or Microsoft 365 publishes nothing itself, but its MX host
/// points at a provider that does. The MX host's parent domain is tried
/// before its registrable domain, which tells Microsoft 365 apart from
/// Outlook.com. Provider lookups here are https only, with no well-known URL.
///
/// # Errors
///
/// The MX lookup's error, [`AutoconfigError::MxSameDomain`] when the MX host
/// is in the address's own domain, or [`AutoconfigError::NotFound`].
pub async fn for_mx<R: MxResolver>(
    cx: &Autoconfig<R>,
    domain: &str,
    email: &str,
) -> Result<AccountConfig, AutoconfigError> {
    let domain = sanitize::hostname(domain)?;
    let mx_host = best_mx_host(&cx.dns, &domain).await?;
    let base = registrable_domain(&mx_host)
        .ok_or_else(|| AutoconfigError::InvalidHostname(mx_host.clone()))?;
    if base == domain {
        return Err(AutoconfigError::MxSameDomain { domain });
    }
    let mut queue = Vec::new();
    if let Some(parent) = next_subdomain(&mx_host).filter(|parent| *parent != base) {
        queue.extend(mx_lookups(cx, parent, email));
    }
    queue.extend(mx_lookups(cx, base, email));
    let (_, mut config) = first_successful(queue)
        .await
        .map_err(AutoconfigError::NotFound)?;
    config.source = ConfigSource::Mx;
    Ok(config)
}
// ANCHOR_END: for_mx

fn mx_lookups<'a, R: MxResolver>(
    cx: &'a Autoconfig<R>,
    domain: String,
    email: &'a str,
) -> [Lookup<'a>; 2] {
    let isp = IspOptions {
        https_only: true,
        use_well_known: false,
    };
    let for_db = domain.clone();
    [
        async move { from_isp(cx, &domain, email, isp).await }.boxed(),
        async move { from_ispdb(cx, &for_db).await }.boxed(),
    ]
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sources_mx_tests.rs"]
mod mx_tests;
