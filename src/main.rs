use std::{env, str::FromStr};

use ddtrace::{formatter::DatadogFormatter, set_global_propagator, tracer::build_layer};
use log::Level;
use opentelemetry_appender_log::OpenTelemetryLogBridge;
use opentelemetry_sdk::{Resource, logs::SdkLoggerProvider};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod work;

fn init_logger_provider(service_name: String) -> SdkLoggerProvider {
    let resource = Resource::builder().with_service_name(service_name).build();

    let exporter = opentelemetry_otlp::LogExporter::builder()
        .with_tonic()
        .build()
        .expect("Failed to create log exporter");

    let logger_provider = opentelemetry_sdk::logs::SdkLoggerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(resource)
        .build();

    // Setup Log Appender for the log crate
    let otel_log_appender = OpenTelemetryLogBridge::new(&logger_provider);
    log::set_boxed_logger(Box::new(otel_log_appender)).unwrap();

    // Read maximum log level from the enironment, using INFO if it's missing or
    // we can't parse it.
    let max_level = env::var("LOG_LEVEL")
        .ok()
        .and_then(|l| Level::from_str(l.to_lowercase().as_str()).ok())
        .unwrap_or(Level::Info);
    log::set_max_level(max_level.to_level_filter());

    logger_provider
}

#[tokio::main]
async fn main() -> Result<(), ddtrace::error::Error> {
    let service_name = std::env::var("DD_SERVICE").unwrap_or("my-service".to_string());
    let (tracing_layer, _guard) = build_layer(service_name.clone())?;
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .event_format(DatadogFormatter),
        )
        .with(tracing_layer)
        .init();
    set_global_propagator();

    let provider = init_logger_provider(service_name.clone());

    work::assorted_work().await;

    provider.force_flush();
    provider.shutdown();

    Ok(())
}
