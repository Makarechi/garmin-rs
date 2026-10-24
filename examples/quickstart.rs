//! Prints a short overview of the last week.
//!
//! ```sh
//! GARMIN_PERSONAL_API_KEY=... cargo run --example quickstart
//! ```

use garmin_rs::Client;
use garmin_rs::chrono::{Days, Local};

#[tokio::main]
async fn main() -> garmin_rs::Result<()> {
    let client = Client::from_env()?;

    let settings = client.user_settings().await?;
    println!(
        "Hello, {}!",
        settings.display_name.as_deref().unwrap_or("athlete")
    );

    let today = Local::now().date_naive();
    let yesterday = today - Days::new(1);
    let summary = client.daily_summary(yesterday).await?;
    println!(
        "Yesterday: {} steps, {} kcal, resting heart rate {} bpm",
        summary.total_steps.unwrap_or_default(),
        summary.total_kilocalories.unwrap_or_default(),
        summary.resting_heart_rate.unwrap_or_default(),
    );

    println!("\nSteps in the last 7 days:");
    for day in client.daily_steps(today - Days::new(6), today).await? {
        let date = day.calendar_date.map(|d| d.to_string()).unwrap_or_default();
        println!(
            "  {date}  {:>6} / {}",
            day.total_steps.unwrap_or_default(),
            day.step_goal.unwrap_or_default(),
        );
    }
    Ok(())
}
