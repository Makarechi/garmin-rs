//! Lists recent activities and downloads the original file of the latest one.
//!
//! ```sh
//! GARMIN_PERSONAL_API_KEY=... cargo run --example activities
//! ```

use garmin_rs::{ActivitySearch, Client};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;

    let activities = client
        .search_activities(&ActivitySearch::new().limit(10))
        .await?;
    println!("{:<19}  {:<20}  {:>8}  {:>8}", "Start", "Type", "km", "min");
    for activity in &activities {
        println!(
            "{:<19}  {:<20}  {:>8.2}  {:>8.1}",
            activity
                .start_time_local
                .map(|t| t.to_string())
                .unwrap_or_default(),
            activity
                .activity_type
                .as_ref()
                .and_then(|t| t.type_key.as_deref())
                .unwrap_or("?"),
            activity.distance.unwrap_or_default() / 1000.0,
            activity.duration.unwrap_or_default() / 60.0,
        );
    }

    let Some(id) = activities.first().and_then(|a| a.activity_id) else {
        println!("No activities found.");
        return Ok(());
    };

    let details = client.activity(id).await?;
    if let Some(stats) = details.summary {
        println!(
            "\nLatest activity: average heart rate {:?} bpm, elevation gain {:?} m",
            stats.average_hr, stats.elevation_gain,
        );
    }

    let zip = client.download_activity(id).await?;
    let file_name = format!("activity-{id}.zip");
    tokio::fs::write(&file_name, &zip).await?;
    println!("Saved the original activity file to {file_name}");
    Ok(())
}
