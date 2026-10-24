//! Tests against the real Garmin Connect Personal API.
//!
//! These are ignored by default. To run them, set `GARMIN_PERSONAL_API_KEY` and run:
//!
//! ```sh
//! cargo test --test live -- --ignored --test-threads 1
//! ```
//!
//! They only read data, and they check that every response deserializes; they
//! do not print personal data.

use std::collections::HashSet;

use chrono::{Days, Local, NaiveDate};
use garmin_rs::{ActivitySearch, Client, Error};

fn client() -> Client {
    Client::from_env().expect("set GARMIN_PERSONAL_API_KEY to run the live tests")
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn days_ago(days: u64) -> NaiveDate {
    today() - Days::new(days)
}

/// Some endpoints are unavailable for some accounts; tolerate API errors from
/// them but still fail on decoding errors.
fn allow_api_error<T>(result: garmin_rs::Result<T>) {
    match result {
        Ok(_) | Err(Error::Api { .. }) => {}
        Err(err) => panic!("{err}"),
    }
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn activities() {
    let client = client();
    let activities = client
        .search_activities(&ActivitySearch::new().limit(100))
        .await
        .unwrap();

    // Fetch details for one activity of each type.
    let mut seen = HashSet::new();
    for summary in &activities {
        let type_key = summary
            .activity_type
            .as_ref()
            .and_then(|t| t.type_key.clone());
        if !seen.insert(type_key) {
            continue;
        }
        let id = summary.activity_id.unwrap();
        let activity = client.activity(id).await.unwrap();
        assert_eq!(activity.activity_id, Some(id));
        client.activity_workouts(id).await.unwrap();
    }

    if let Some(id) = activities.first().and_then(|a| a.activity_id) {
        let zip = client.download_activity(id).await.unwrap();
        assert!(zip.starts_with(b"PK"), "expected a ZIP archive");
    }
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn activity_search_filters() {
    let search = ActivitySearch::new()
        .start_date(days_ago(365))
        .end_date(today())
        .min_distance(1)
        .limit(5);
    for activity in client().search_activities(&search).await.unwrap() {
        assert!(activity.distance.unwrap_or_default() >= 1.0);
    }
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn daily_summaries() {
    let client = client();
    client.daily_summary(days_ago(1)).await.unwrap();
    let days = client.daily_summaries(days_ago(30), today()).await.unwrap();
    assert_ne!(days.len(), 0);
    client.daily_steps(days_ago(27), today()).await.unwrap();
    client.daily_stress(days_ago(27), today()).await.unwrap();
    client.daily_hydration(days_ago(30), today()).await.unwrap();
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn sleep_and_hrv() {
    let client = client();
    client.sleep(days_ago(1)).await.unwrap();
    client.sleep_summaries(days_ago(30), today()).await.unwrap();
    client.hrv(days_ago(1)).await.unwrap();
    client.hrv_summaries(days_ago(30), today()).await.unwrap();
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn heart_rate_and_wellness() {
    let client = client();
    client.daily_heart_rate(days_ago(1)).await.unwrap();
    client.heart_rate_zones().await.unwrap();
    client.body_battery(days_ago(30), today()).await.unwrap();
    client.daily_spo2(days_ago(1)).await.unwrap();
    client
        .wellness_activities(days_ago(30), today())
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn weight_and_goals() {
    let client = client();
    client.weight_range(days_ago(365), today()).await.unwrap();
    client.weight_goals(days_ago(365), today()).await.unwrap();
    allow_api_error(client.weigh_ins(days_ago(30), today()).await);
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn other_endpoints() {
    let client = client();
    client.user_settings().await.unwrap();
    client.fitness_age(today()).await.unwrap();
    client.nutrition(days_ago(1)).await.unwrap();
    client.menstrual_cycle_summary(today()).await.unwrap();
    client.menstrual_cycle_day(today(), today()).await.unwrap();
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn invalid_requests_return_api_errors() {
    let client = client();
    let err = client.activity(1).await.unwrap_err();
    assert_eq!(err.status(), Some(404));
    let err = client
        .daily_steps(days_ago(120), today())
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(400));
}

#[tokio::test]
#[ignore = "requires GARMIN_PERSONAL_API_KEY"]
async fn invalid_api_key_is_unauthorized() {
    let err = Client::new("not-a-real-key")
        .user_settings()
        .await
        .unwrap_err();
    assert!(err.is_unauthorized(), "{err}");
}
