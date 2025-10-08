use ddtrace::{formatter::DatadogFormatter, set_global_propagator, tracer::build_layer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod work;

#[tokio::main]
async fn main() -> Result<(), ddtrace::error::Error> {
    let service_name = std::env::var("DD_SERVICE").unwrap_or("my-service".to_string());
    let (tracing_layer, _guard) = build_layer(service_name)?;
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

    work::assorted_work().await;

    Ok(())
}
