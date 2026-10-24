# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0]

### Added

- `Client` for the Garmin Connect Personal API, with automatic access token
  exchange, caching, and refresh.
- Methods for every Personal API endpoint: activities (search, details,
  workouts, and original file downloads), daily summaries, steps, stress,
  hydration, sleep, HRV, heart rate and heart rate zones, Body Battery, SpO2,
  wellness activities, weight and weight goals, nutrition, menstrual cycle
  tracking, Fitness Age, and user settings.
- Typed, documented response models in `garmin_rs::models`.
- `ActivitySearch` builder for activity search filters and pagination.
- `rustls` (default) and `native-tls` TLS backends.
