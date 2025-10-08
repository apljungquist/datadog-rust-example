use tokio::task::JoinSet;
use tracing::{
    debug, debug_span, error, error_span, info, info_span, instrument, log, warn, warn_span,
};

#[instrument]
async fn work(n: u32) {
    info!(number = n, "Processing some work");
    tokio::time::sleep(std::time::Duration::from_millis(n.into())).await;
}

#[instrument]
async fn events() {
    debug!("My debug event");
    info!("My info event");
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    warn!("My warn event");
    error!("My error event");
}

#[instrument]
async fn logs() {
    log::debug!("My debug log");
    log::info!("My info log");
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    log::warn!("My warn log");
    log::error!("My error log");
}

#[instrument]
async fn spans() {
    debug_span!("My debug span");
    info_span!("My info span");
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    warn_span!("My warn span");
    error_span!("My error span");
}

#[instrument]
pub async fn sequential() {
    for i in (0..100).step_by(20) {
        work(i).await;
    }
}

#[instrument]
pub async fn concurrent() {
    let mut tasks = JoinSet::new();
    for i in (0..100).step_by(20) {
        tasks.spawn(work(i));
    }
    tasks.join_all().await;
}

#[instrument]
pub async fn assorted_work() {
    events().await;
    logs().await;
    spans().await;
    sequential().await;
    concurrent().await;
}
