# datadog rust example app
A simple-to-follow, working example of how to integrate the popular [tracing] crate with Datadog.

This is an amalgamation of:
- the [ddtrace], which sends telemetry from the `tracing` crate correctly except logs which are converted to events, and
- the [pass-image-api] app, which sends all telemetry from the `tracing` crate as logs.

I think I also got the examples from these projects to work to some extent:
- [datadog-tracing]
- [komoju-datadog]
- [opentelemetry-datadog]

[datadog-tracing]: https://github.com/will-bank/datadog-tracing
[ddtrace]: https://github.com/Validus-Risk-Management/ddtrace
[komoju-datadog]: https://github.com/komoju/komoju-datadog
[pass-image-api]: https://github.com/DataDog/sdlc-gitops-sample-stack/tree/main/apps/pass-image-api
[opentelemetry-datadog]: https://github.com/open-telemetry/opentelemetry-rust-contrib/tree/main/opentelemetry-datadog
[tracing]: https://crates.io/teams/github:tokio-rs:publish-tracing

## Usage

1. Start the agent like `DD_API_KEY=<YOUR_DATADOG_API_KEY> ./agent.sh`.
2. Run the app like `cargo run`.