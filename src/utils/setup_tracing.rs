use tracing::level_filters::LevelFilter;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub fn setup_tracing() {
    tracing_subscriber::registry()
        .with(
            // stdout layer, to view everything in the console
            tracing_subscriber::fmt::layer()
                .compact()
                .with_ansi(true)
                .with_filter(LevelFilter::INFO),
        )
        .init();
}

pub fn setup_tracing_with_level(level_filter: LevelFilter) {
    tracing_subscriber::registry()
        .with(
            // stdout layer, to view everything in the console
            tracing_subscriber::fmt::layer()
                .compact()
                .with_ansi(true)
                .with_filter(level_filter),
        )
        .init();
}
