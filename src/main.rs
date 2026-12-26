use sentry_tracing::{BreadcrumbLayer, ErrorLayer, SpanLayer};
use std::sync::Arc;
use tracing::level_filters::LevelFilter;
use tracing::{Level, info};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::prelude::*;
use xenos::config::Config;

/// Starts the Xenos application. It reads the application [Config], initializes [sentry] and [tracing]
/// and starts the Xenos service.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // read config from config files and environment variables
    let config = Arc::new(Config::new()?);

    // initialize sentry
    let _sentry = sentry::init((
        config
            .sentry
            .enabled
            .then_some(config.sentry.address.clone()),
        sentry::ClientOptions::new()
            .debug(config.sentry.debug)
            .maybe_release(sentry::release_name!())
            .environment(config.sentry.environment.clone()),
    ));

    // initialize logging with the sentry hook
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer().compact().with_filter(
                EnvFilter::builder()
                    .with_default_directive(LevelFilter::INFO.into())
                    .from_env_lossy(),
            ),
        )
        .with(SpanLayer::new().with_filter(LevelFilter::INFO))
        .with(BreadcrumbLayer::new().with_filter(filter_fn(|metadata| {
            matches!(*metadata.level(), Level::WARN | Level::INFO)
        })))
        .with(ErrorLayer::new().with_filter(LevelFilter::ERROR))
        .init();
    if _sentry.is_enabled() {
        info!("sentry is enabled");
    }

    // run xenos blocking
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(async { xenos::start(config).await })
}
