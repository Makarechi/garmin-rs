use std::time::Duration;

use chrono::NaiveDate;

/// Filters, sorting, and pagination for [`Client::search_activities`].
///
/// Every filter is optional. With no filters, a search returns the 99 most recent
/// activities, newest first, excluding the individual legs of multisport
/// activities.
///
/// [`Client::search_activities`]: crate::Client::search_activities
///
/// # Examples
///
/// ```
/// use std::time::Duration;
///
/// use garmin_rs::chrono::NaiveDate;
/// use garmin_rs::ActivitySearch;
///
/// // Runs of at least 10 km and 45 minutes in March 2024.
/// let search = ActivitySearch::new()
///     .activity_type("running")
///     .start_date(NaiveDate::from_ymd_opt(2024, 3, 1).unwrap())
///     .end_date(NaiveDate::from_ymd_opt(2024, 3, 31).unwrap())
///     .min_distance(10_000)
///     .min_duration(Duration::from_secs(45 * 60))
///     .limit(50);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
#[must_use]
pub struct ActivitySearch {
    start: Option<u32>,
    limit: Option<u32>,
    favorite: Option<bool>,
    sort_order: Option<SortOrder>,
    sort_by: Option<String>,
    include_children: bool,
    text: Option<String>,
    activity_type: Option<String>,
    activity_sub_type: Option<String>,
    event_type: Option<String>,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    min_distance: Option<u64>,
    max_distance: Option<u64>,
    min_duration: Option<Duration>,
    max_duration: Option<Duration>,
    min_elapsed_duration: Option<Duration>,
    max_elapsed_duration: Option<Duration>,
    min_elevation_gain: Option<u64>,
    max_elevation_gain: Option<u64>,
    bounding_box: Option<[f64; 4]>,
    min_max_depth: Option<u64>,
    max_max_depth: Option<u64>,
    deco_dive: Option<bool>,
    min_bottom_time: Option<Duration>,
    max_bottom_time: Option<Duration>,
    min_average_power: Option<u64>,
    excluded_sub_types: Vec<String>,
    required_fields: Vec<String>,
}

/// The direction in which [`ActivitySearch`] results are sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortOrder {
    /// Smallest or oldest first.
    Ascending,
    /// Largest or newest first. This is the default.
    Descending,
}

impl ActivitySearch {
    /// Creates a search with no filters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the zero-based offset of the first activity to return. Defaults to `0`.
    ///
    /// Use with [`limit`](Self::limit) to page through results.
    pub fn start(mut self, start: u32) -> Self {
        self.start = Some(start);
        self
    }

    /// Sets the maximum number of activities to return. Defaults to `99`.
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Returns only favorite activities (`true`) or only non-favorites (`false`).
    pub fn favorite(mut self, favorite: bool) -> Self {
        self.favorite = Some(favorite);
        self
    }

    /// Sets the sort direction. Defaults to [`SortOrder::Descending`].
    pub fn sort_order(mut self, order: SortOrder) -> Self {
        self.sort_order = Some(order);
        self
    }

    /// Sets the activity field to sort by, such as `name`, `distance`, or
    /// `duration`. Defaults to the local start time.
    pub fn sort_by(mut self, field: impl Into<String>) -> Self {
        self.sort_by = Some(field.into());
        self
    }

    /// Includes child activities, such as the individual legs of a multisport
    /// activity, which are excluded by default.
    pub fn include_children(mut self) -> Self {
        self.include_children = true;
        self
    }

    /// Returns only activities whose name or description contains `text`.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Returns only activities of a parent activity type, such as `running` or
    /// `cycling`.
    ///
    /// This must be a parent type; use [`activity_sub_type`](Self::activity_sub_type)
    /// for subtypes such as `trail_running`.
    pub fn activity_type(mut self, type_key: impl Into<String>) -> Self {
        self.activity_type = Some(type_key.into());
        self
    }

    /// Returns only activities of a subtype, such as `trail_running` or
    /// `road_cycling`.
    ///
    /// If [`activity_type`](Self::activity_type) is also set, the subtype must
    /// belong to it.
    pub fn activity_sub_type(mut self, type_key: impl Into<String>) -> Self {
        self.activity_sub_type = Some(type_key.into());
        self
    }

    /// Excludes activities of a subtype. Call repeatedly to exclude several.
    pub fn exclude_activity_sub_type(mut self, type_key: impl Into<String>) -> Self {
        self.excluded_sub_types.push(type_key.into());
        self
    }

    /// Returns only activities with an event type such as `race`, `training`,
    /// `recreation`, `fitness`, `specialEvent`, or `uncategorized`.
    pub fn event_type(mut self, type_key: impl Into<String>) -> Self {
        self.event_type = Some(type_key.into());
        self
    }

    /// Returns only activities that started on or after this local date.
    pub fn start_date(mut self, date: NaiveDate) -> Self {
        self.start_date = Some(date);
        self
    }

    /// Returns only activities that started on or before this local date.
    pub fn end_date(mut self, date: NaiveDate) -> Self {
        self.end_date = Some(date);
        self
    }

    /// Returns only activities at least this long, in meters.
    pub fn min_distance(mut self, meters: u64) -> Self {
        self.min_distance = Some(meters);
        self
    }

    /// Returns only activities at most this long, in meters.
    pub fn max_distance(mut self, meters: u64) -> Self {
        self.max_distance = Some(meters);
        self
    }

    /// Returns only activities whose timer duration is at least `duration`.
    ///
    /// Durations are sent with one-second precision.
    pub fn min_duration(mut self, duration: Duration) -> Self {
        self.min_duration = Some(duration);
        self
    }

    /// Returns only activities whose timer duration is at most `duration`.
    pub fn max_duration(mut self, duration: Duration) -> Self {
        self.max_duration = Some(duration);
        self
    }

    /// Returns only activities whose elapsed duration, including pauses, is at
    /// least `duration`.
    pub fn min_elapsed_duration(mut self, duration: Duration) -> Self {
        self.min_elapsed_duration = Some(duration);
        self
    }

    /// Returns only activities whose elapsed duration, including pauses, is at
    /// most `duration`.
    pub fn max_elapsed_duration(mut self, duration: Duration) -> Self {
        self.max_elapsed_duration = Some(duration);
        self
    }

    /// Returns only activities with at least this much total elevation gain, in
    /// meters.
    pub fn min_elevation_gain(mut self, meters: u64) -> Self {
        self.min_elevation_gain = Some(meters);
        self
    }

    /// Returns only activities with at most this much total elevation gain, in
    /// meters.
    pub fn max_elevation_gain(mut self, meters: u64) -> Self {
        self.max_elevation_gain = Some(meters);
        self
    }

    /// Returns only activities that started inside a bounding box, given in
    /// decimal degrees.
    pub fn bounding_box(mut self, north: f64, east: f64, south: f64, west: f64) -> Self {
        self.bounding_box = Some([north, east, south, west]);
        self
    }

    /// Returns only dives whose maximum depth is at least this deep, in
    /// centimeters.
    pub fn max_depth_at_least(mut self, centimeters: u64) -> Self {
        self.min_max_depth = Some(centimeters);
        self
    }

    /// Returns only dives whose maximum depth is at most this deep, in
    /// centimeters.
    pub fn max_depth_at_most(mut self, centimeters: u64) -> Self {
        self.max_max_depth = Some(centimeters);
        self
    }

    /// Returns only decompression dives (`true`) or only non-decompression dives
    /// (`false`).
    pub fn deco_dive(mut self, deco: bool) -> Self {
        self.deco_dive = Some(deco);
        self
    }

    /// Returns only dives with at least this much bottom time.
    pub fn min_bottom_time(mut self, duration: Duration) -> Self {
        self.min_bottom_time = Some(duration);
        self
    }

    /// Returns only dives with at most this much bottom time.
    pub fn max_bottom_time(mut self, duration: Duration) -> Self {
        self.max_bottom_time = Some(duration);
        self
    }

    /// Returns only activities with at least this average power, in watts.
    pub fn min_average_power(mut self, watts: u64) -> Self {
        self.min_average_power = Some(watts);
        self
    }

    /// Returns only activities where `field` (for example `averageHR`) has a
    /// value. Call repeatedly to require several fields.
    pub fn require_field(mut self, field: impl Into<String>) -> Self {
        self.required_fields.push(field.into());
        self
    }

    /// Converts the search into query parameters.
    pub(crate) fn to_query(&self) -> Vec<(&'static str, String)> {
        fn secs(duration: Option<Duration>) -> Option<u64> {
            duration.map(|d| d.as_secs())
        }

        let mut query = Vec::new();
        let mut push = |key: &'static str, value: Option<String>| {
            if let Some(value) = value {
                query.push((key, value));
            }
        };
        push("start", self.start.map(|v| v.to_string()));
        push("limit", self.limit.map(|v| v.to_string()));
        push("favorite", self.favorite.map(|v| u8::from(v).to_string()));
        push(
            "sortOrder",
            self.sort_order.map(|order| match order {
                SortOrder::Ascending => "asc".to_owned(),
                SortOrder::Descending => "desc".to_owned(),
            }),
        );
        push("sortBy", self.sort_by.clone());
        push(
            "excludeChildren",
            self.include_children.then(|| "false".to_owned()),
        );
        push("search", self.text.clone());
        push("activityType", self.activity_type.clone());
        push("activitySubType", self.activity_sub_type.clone());
        push("eventType", self.event_type.clone());
        push("startDate", self.start_date.map(|d| d.to_string()));
        push("endDate", self.end_date.map(|d| d.to_string()));
        push("minDistance", self.min_distance.map(|v| v.to_string()));
        push("maxDistance", self.max_distance.map(|v| v.to_string()));
        push(
            "minDuration",
            secs(self.min_duration).map(|v| v.to_string()),
        );
        push(
            "maxDuration",
            secs(self.max_duration).map(|v| v.to_string()),
        );
        push(
            "minElapsedDuration",
            secs(self.min_elapsed_duration).map(|v| v.to_string()),
        );
        push(
            "maxElapsedDuration",
            secs(self.max_elapsed_duration).map(|v| v.to_string()),
        );
        push(
            "minElevation",
            self.min_elevation_gain.map(|v| v.to_string()),
        );
        push(
            "maxElevation",
            self.max_elevation_gain.map(|v| v.to_string()),
        );
        if let Some([north, east, south, west]) = self.bounding_box {
            push("upperLatitude", Some(north.to_string()));
            push("rightLongitude", Some(east.to_string()));
            push("lowerLatitude", Some(south.to_string()));
            push("leftLongitude", Some(west.to_string()));
        }
        push("lowerMaxDepth", self.min_max_depth.map(|v| v.to_string()));
        push("upperMaxDepth", self.max_max_depth.map(|v| v.to_string()));
        push("decoDive", self.deco_dive.map(|v| v.to_string()));
        push(
            "minBottomTime",
            secs(self.min_bottom_time).map(|v| v.to_string()),
        );
        push(
            "maxBottomTime",
            secs(self.max_bottom_time).map(|v| v.to_string()),
        );
        push("minAvgPower", self.min_average_power.map(|v| v.to_string()));
        for sub_type in &self.excluded_sub_types {
            push("excludedActivitySubType", Some(sub_type.clone()));
        }
        for field in &self.required_fields {
            push("requiredField", Some(field.clone()));
        }
        query
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_search_has_no_parameters() {
        assert_eq!(ActivitySearch::new().to_query(), Vec::new());
    }

    #[test]
    fn parameters_use_api_names_and_units() {
        let query = ActivitySearch::new()
            .start(20)
            .limit(10)
            .favorite(true)
            .sort_order(SortOrder::Ascending)
            .include_children()
            .start_date(NaiveDate::from_ymd_opt(2024, 3, 1).unwrap())
            .min_duration(Duration::from_millis(90_500))
            .bounding_box(1.5, 2.5, -1.5, -2.5)
            .exclude_activity_sub_type("trail_running")
            .exclude_activity_sub_type("treadmill_running")
            .to_query();
        let expected: Vec<(&str, String)> = vec![
            ("start", "20".into()),
            ("limit", "10".into()),
            ("favorite", "1".into()),
            ("sortOrder", "asc".into()),
            ("excludeChildren", "false".into()),
            ("startDate", "2024-03-01".into()),
            ("minDuration", "90".into()),
            ("upperLatitude", "1.5".into()),
            ("rightLongitude", "2.5".into()),
            ("lowerLatitude", "-1.5".into()),
            ("leftLongitude", "-2.5".into()),
            ("excludedActivitySubType", "trail_running".into()),
            ("excludedActivitySubType", "treadmill_running".into()),
        ];
        assert_eq!(query, expected);
    }
}
