# task-management-system-rust

cargo add axum
cargo add tokio --features macros,rt-multi-thread,net
cargo add serde --features derive
cargo add serde_json
cargo add sqlx --no-default-features --features runtime-tokio,tls-rustls-aws-lc-rs,postgres,migrate,macros,derive,uuid,chrono
cargo add uuid --features v4,serde
cargo add chrono --features serde,clock
cargo add tracing
cargo add tracing-subscriber --features env-filter
cargo add dotenvy

cargo install sqlx-cli --no-default-features --features rustls,postgres

cargo add argon2@0.6.0 --features rand_core


diffrent levels of log 

tracing::error!("database connection failed");
tracing::warn!("retrying the connection");
tracing::info!("server started");
tracing::debug!("request was parsed");
tracing::trace!("checking each request field");