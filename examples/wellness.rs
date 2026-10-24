//! Prints last week's sleep, HRV, Body Battery, and stress.
//!
//! ```sh
//! GARMIN_PERSONAL_API_KEY=... cargo run --example wellness
//! ```

use garmin_rs::Client;
use garmin_rs::chrono::{Days, Local};

fn show<T: std::fmt::Display>(value: Option<T>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

#[tokio::main]
async fn main() -> garmin_rs::Result<()> {
    let client = Client::from_env()?;
    let end = Local::now().date_naive();
    let start = end - Days::new(6);

    // Fetch everything concurrently.
    let (sleep, hrv, body_battery, stress) = tokio::try_join!(
        client.sleep_summaries(start, end),
        client.hrv_summaries(start, end),
        client.body_battery(start, end),
        client.daily_stress(start, end),
    )?;

    println!("Date        Sleep (h)  Score  HRV (ms)  Body Battery  Stress");
    for date in start.iter_days().take_while(|date| *date <= end) {
        let night = sleep.iter().find(|s| s.calendar_date == Some(date));
        let hours = night
            .and_then(|s| s.sleep_time_seconds)
            .map(|secs| format!("{:.1}", f64::from(secs) / 3600.0));
        let score = night
            .and_then(|s| s.sleep_scores.as_ref())
            .and_then(|scores| scores.get("overall").cloned().flatten())
            .and_then(|overall| overall.value);
        let hrv = hrv
            .iter()
            .find(|h| h.calendar_date == Some(date))
            .and_then(|h| h.last_night_avg);
        let battery = body_battery.iter().find(|b| b.date == Some(date)).map(|b| {
            format!(
                "+{}/-{}",
                b.charged.unwrap_or_default(),
                b.drained.unwrap_or_default()
            )
        });
        let stress = stress
            .iter()
            .find(|s| s.calendar_date == Some(date))
            .and_then(|s| s.values.as_ref())
            .and_then(|values| values.get("overallStressLevel").copied().flatten());

        println!(
            "{date}  {:>9}  {:>5}  {:>8}  {:>12}  {:>6}",
            show(hours),
            show(score),
            show(hrv),
            show(battery),
            show(stress),
        );
    }
    Ok(())
}
