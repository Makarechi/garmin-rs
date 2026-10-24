//! An asynchronous Rust client for the [Garmin Connect Personal API].
//!
//! The Personal API gives Garmin Connect users programmatic, read-only access to
//! their own data: activities and original activity files, daily summaries,
//! sleep, heart rate variability (HRV), heart rate, stress, Body Battery, SpO2,
//! weight, nutrition, menstrual cycle tracking, Fitness Age, and profile
//! settings. It is intended for personal use, not for applications serving
//! multiple users.
//!
//! # Getting an API key
//!
//! 1. Sign in to Garmin Connect on the web and open the
//!    [Personal API Key page](https://connect.garmin.com/app/settings/personalApiToken).
//! 2. Select **Create Key**, accept the terms, choose an expiration period
//!    (30 days to one year), and select **Create**.
//! 3. Copy the key immediately. It is shown only once, so store it like a
//!    password.
//!
//! # Quick start
//!
//! Add the crate and an async runtime such as [Tokio](https://tokio.rs):
//!
//! ```toml
//! [dependencies]
//! garmin-rs = "0.1"
//! tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
//! ```
//!
//! Then create a [`Client`] and call any endpoint:
//!
//! ```no_run
//! use garmin_rs::chrono::NaiveDate;
//! use garmin_rs::{ActivitySearch, Client};
//!
//! #[tokio::main]
//! async fn main() -> garmin_rs::Result<()> {
//!     // Reads the API key from the `GARMIN_PERSONAL_API_KEY` environment variable.
//!     let client = Client::from_env()?;
//!
//!     let date = NaiveDate::from_ymd_opt(2024, 3, 15).expect("valid date");
//!     let summary = client.daily_summary(date).await?;
//!     println!("Steps on {date}: {:?}", summary.total_steps);
//!
//!     let runs = client
//!         .search_activities(&ActivitySearch::new().activity_type("running").limit(5))
//!         .await?;
//!     for run in runs {
//!         println!("{:?}: {:?} m", run.activity_name, run.distance);
//!     }
//!     Ok(())
//! }
//! ```
//!
//! # Authentication
//!
//! Personal API keys cannot call the API directly. On the first request,
//! [`Client`] exchanges the key for an access token, which is valid for 24 hours.
//! The token is cached and refreshed automatically before it expires, and the
//! request is retried once if Garmin rejects a cached token. Revoking or deleting
//! the key in Garmin Connect invalidates its tokens; requests then fail with an
//! [`Error::Api`] whose status is `401` (see [`Error::is_unauthorized`]).
//!
//! # Data model
//!
//! Responses are deserialized into the types in [`models`]. Because Garmin omits
//! fields that do not apply to a user, device, or activity, every field is an
//! [`Option`]. Calendar dates are [`chrono::NaiveDate`] and timestamps are
//! [`chrono::NaiveDateTime`]; the field name says whether a timestamp is in UTC
//! (`..._gmt`) or the user's local time (`..._local`). [`chrono`] is re-exported,
//! so you do not need to add it as a dependency.
//!
//! Endpoints that cover a date range take inclusive `start` and `end` dates. Some
//! endpoints limit the length of the range (for example, 28 days for
//! [`Client::daily_steps`]); each method's documentation lists its limit.
//!
//! # Cargo features
//!
//! | Feature      | Default | Description                                                     |
//! |--------------|---------|-----------------------------------------------------------------|
//! | `rustls`     | yes     | Use [rustls](https://docs.rs/rustls) for TLS.                   |
//! | `native-tls` | no      | Use the platform's TLS library (OpenSSL, Secure Transport, SChannel). |
//!
//! To use native TLS instead of rustls:
//!
//! ```toml
//! [dependencies]
//! garmin-rs = { version = "0.1", default-features = false, features = ["native-tls"] }
//! ```
//!
//! At least one TLS feature must be enabled to reach the Garmin API over HTTPS.
//!
//! # Minimum supported Rust version
//!
//! The minimum supported Rust version (MSRV) is 1.85. Raising it is not
//! considered a breaking change.
//!
//! # Disclaimer
//!
//! This is an unofficial client. It is not affiliated with or endorsed by Garmin
//! Ltd. Garmin and Garmin Connect are trademarks of Garmin Ltd. or its
//! subsidiaries. Use of the Personal API is subject to Garmin's terms.
//!
//! [Garmin Connect Personal API]: https://developer.garmin.com/gc-developer-program/personal/

mod api;
mod client;
mod error;
pub mod models;
mod search;
mod serde_helpers;

pub use chrono;
pub use serde_json;

pub use crate::client::{API_KEY_ENV_VAR, Client, ClientBuilder};
pub use crate::error::{Error, Result};
pub use crate::search::{ActivitySearch, SortOrder};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
