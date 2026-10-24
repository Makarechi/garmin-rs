#!/usr/bin/env python3
"""Generate `src/models/*.rs` and `tests/fixtures/*.json` from Garmin's OpenAPI spec.

Usage:
    python3 scripts/generate_models.py [path/to/openapi.json]

Without an argument, the spec is extracted from the Garmin Connect Personal API
Swagger page (https://developer.garmin.com/gc-developer-program/personal/swagger-docs/),
which embeds it in a JavaScript bundle.

The published spec disagrees with the live API in a few places (for example,
Java `LocalTime`/`UUID` values documented as objects but sent as strings, and
date-times sent as epoch milliseconds). Those corrections live in the tables
below, so regenerating keeps them. Run `cargo fmt` after generating.
"""

import json
import os
import re
import sys
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS_URL = "https://developer.garmin.com/gc-developer-program/personal/swagger-docs/"

# Modules, in priority order. A schema lives in the first module whose
# endpoints reference it.
MODULES = [
    ("activity", "Activities, activity details, splits, and workouts.",
     ["/activity-service", "/activitylist-service"]),
    ("daily_summary", "Daily wellness summaries, steps, stress, and hydration.",
     ["/usersummary-service"]),
    ("sleep", "Sleep scores, stages, and sleep need.", ["/sleep-service"]),
    ("hrv", "Heart rate variability (HRV).", ["/hrv-service"]),
    ("heart_rate", "Daily heart rate and heart rate zones.",
     ["/wellness-service/wellness/dailyHeartRate", "/biometric-service"]),
    ("wellness", "Body Battery, SpO2, and wellness activities.",
     ["/wellness-service", "/wellnessactivity-service"]),
    ("weight", "Weight measurements and weight goals.", ["/weight-service", "/goal-service"]),
    ("nutrition", "Food logs, meals, and nutrition goals.", ["/nutrition-service"]),
    ("menstrual_cycle", "Menstrual cycle and pregnancy tracking.", ["/periodichealth-service"]),
    ("fitness_age", "Fitness Age.", ["/fitnessage-service"]),
    ("user", "User profile settings.", ["/userprofile-service"]),
]

# Schemas that are not generated: Java value types the API serializes as
# strings (mapped to chrono/String below), and list wrappers the client unwraps.
SPECIAL = {
    "ConnectDate": ("NaiveDate", "date"),
    "ConnectTimestamp": ("NaiveDateTime", "timestamp"),
    "LocalTime": ("NaiveTime", "time"),
    "UUID": ("String", "uuid"),
    "GarminUUID": ("String", "uuid"),
}
SKIP = {"ApiDocumentListUserDailySummaryV2DTO", "HrvDailySummaryDTO"}

RENAMES = {
    "MultiValueWellnessChartItemDTO": "DailyStress",
    "UserDailyHydrationDTO": "DailyHydration",
    "StepsDailyStatDTO": "DailySteps",
    "UserDailySummaryDto": "DailySummary",
    "UserDailySummaryV2DTO": "DailySummaryV2",
    "DailySpO2AndAcclimationDTO": "DailySpo2",
    "DateWeightDTO": "WeightMeasurement",
    "SummaryDTO": "ActivityStats",
    "MetadataDTO": "ActivityMetadata",
}

# Which `Client` methods return each top-level schema (used in docs).
ROOTS = {
    "ActivitySummaryDTO": ["activity"],
    "ActivityWorkoutDTO": ["activity_workouts"],
    "SummarizedActivityDTO": ["search_activities"],
    "HeartRateZonesDTO": ["heart_rate_zones"],
    "FitnessAgeDTO": ["fitness_age"],
    "UserGoalsRangeDTO": ["weight_goals"],
    "HrvChartDTO": ["hrv"],
    "HrvSummaryDTO": ["hrv_summaries"],
    "DailyNutritionSummaryDTO": ["nutrition"],
    "MenstrualCycleSummaryDTO": ["menstrual_cycle_summary"],
    "DetailedMenstrualCycleDayDTO": ["menstrual_cycle_day"],
    "DailySleepDTO": ["sleep", "sleep_summaries"],
    "UserSettingsDTO": ["user_settings"],
    "UserDailyHydrationDTO": ["daily_hydration"],
    "StepsDailyStatDTO": ["daily_steps"],
    "MultiValueWellnessChartItemDTO": ["daily_stress"],
    "UserDailySummaryDto": ["daily_summary"],
    "UserDailySummaryV2DTO": ["daily_summaries"],
    "DateWeightDTO": ["weigh_ins"],
    "WeightRangeDTO": ["weight_range"],
    "BodyBatteryDailyReportDTO": ["body_battery"],
    "DailySpO2AndAcclimationDTO": ["daily_spo2"],
    "DailyHeartRateDTO": ["daily_heart_rate"],
    "WellnessActivitySummaryDTO": ["wellness_activities"],
}

# Fields whose live representation differs from the spec.
FIELD_OVERRIDES = {
    ("LoggedFoodDTO", "mealDateTimeWithOffset"): ("DateTime<FixedOffset>", None),
    ("FitnessAgeDTO", "lastUpdated"): ("NaiveDateTime", "timestamp"),
    ("FitnessAgeComponent", "lastMeasurementDate"): ("NaiveDate", "date"),
    ("DailySleepDTO", "calendarDate"): ("NaiveDate", "date"),
}

# Docs for schemas the spec leaves undocumented.
STRUCT_DOCS = {
    "ActivitySummaryDTO": "Detailed summary of a single activity, including metadata, measurements, and split summaries.",
    "EventTypeDTO": "Event classification of an activity, such as race, training, or recreation.",
    "MetadataDTO": "Metadata about an activity, such as its source file format, upload time, sensors, and images.",
    "UserInfoDto": "Profile information of the user who owns an activity.",
    "ActivityImageDTO": "An image the user attached to an activity.",
    "SummaryDTO": "Summary measurements and statistics for an activity.",
    "UnitDTO": "A unit of measurement, identified by its key (for example `kilogram` or `meter`).",
    "SplitSummaryDTO": "Aggregated measurements for all splits of one split type (such as intervals, climbs, or dives) within an activity.",
    "GradeValueDTO": "A climbing or bouldering grade together with its grading scale.",
    "ActivityWorkoutDTO": "A structured workout performed during an activity.",
    "SummarizedActivityDTO": "A condensed activity record, as returned by activity search.",
    "SummarizedExerciseSet": "Aggregated statistics for one exercise category in a strength training activity.",
    "SummarizedDiveInfoDTO": "Condensed dive details for an activity in search results.",
    "SummarizedDiveGasDTO": "Condensed gas mixture information for a dive.",
    "MinimalSplitSummaryDTO": "Condensed split statistics for an activity in search results.",
    "FitnessAgeDTO": "Fitness Age as of a calendar date, with the components that contributed to it.",
    "FitnessAgeComponent": "One input to the Fitness Age calculation, such as resting heart rate or BMI, with its target value.",
    "UserGoalsRangeDTO": "Effective weight goals and goal ranges for a date interval.",
    "UserGoalDTO": "A weight goal record.",
    "UserGoalHighLowRangeDTO": "A low/high weight goal range effective for part of a date interval.",
    "HrvChartDTO": "Heart rate variability (HRV) summary and individual readings for one night.",
    "HrvReadingDTO": "A single heart rate variability (HRV) reading.",
    "MenstrualCycleAnalysisDTO": "Analysis of the user's menstrual cycle.",
    "BabyMovementDTO": "A logged baby movement (kick count) session during pregnancy.",
    "DailySleepDTO": "Sleep data for one night: timing, sleep stages, scores, and sleep need.",
    "SleepScoreItem": "One sleep score component with its qualitative label and optimal range.",
    "DailyNapDTO": "A nap recorded during the day.",
    "UserSettingsDTO": "The user's profile settings, such as locale, measurement system, and display formats.",
    "DayOfWeekDTO": "A day of the week.",
    "UnitFormatDTO": "A display format preference, such as the preferred time or date format.",
    "HydrationContainer": "A hydration container, such as a bottle, configured by the user.",
    "UserDailyHydrationDTO": "Hydration totals for one calendar day.",
    "StepsDailyStatDTO": "Step count, distance, and step goal for one calendar day.",
    "MultiValueWellnessChartItemDTO": "Stress statistics for one calendar day.",
    "UserDailySummaryDto": "Wellness summary for one calendar day: steps, calories, heart rate, stress, Body Battery, and more.",
    "BodyBatteryDynamicFeedbackEventDTO": "A Body Battery feedback event describing the user's Body Battery state at a point in time.",
    "BodyBatteryActivityEventDTO": "An event, such as sleep or an activity, that affected Body Battery.",
    "BodyBatteryActivityEventV2DTO": "An event, such as sleep or an activity, that affected Body Battery.",
    "JetLagV2DTO": "Jet lag information for a trip.",
    "BodyBatteryDailyReportDTO": "Body Battery report for one calendar day, including raw readings and events.",
    "BodyBatteryValueDescriptorDTO": "Describes one column of the rows in [`BodyBatteryDailyReport::body_battery_values_array`](crate::models::BodyBatteryDailyReport::body_battery_values_array).",
    "SPO2ValueDescriptorDTO": "Describes one column of the rows in [`DailySpo2::spo2_single_values`](crate::models::DailySpo2::spo2_single_values).",
    "SPO2AcclimationValueDescriptorDTO": "Describes one column of the rows in [`DailySpo2::spo2_hourly_averages`](crate::models::DailySpo2::spo2_hourly_averages).",
    "MonitoringEnvironmentValueDescriptorDTO": "Describes one column of the rows in [`DailySpo2::monitoring_environment_values`](crate::models::DailySpo2::monitoring_environment_values).",
    "DailySpO2AndAcclimationDTO": "Blood oxygen saturation (SpO2) readings and acclimation data for one calendar day.",
    "DailyHeartRateDTO": "Heart rate readings and statistics for one calendar day.",
    "HeartRateValueDescriptorDTO": "Describes one column of the rows in [`DailyHeartRate::heart_rate_values`](crate::models::DailyHeartRate::heart_rate_values).",
    "WellnessActivitySummaryDTO": "Summary of a wellness activity, such as a health monitoring session.",
}

# Fields the live API returns that the spec omits.
EXTRA_FIELDS = {
    "DateWeightDTO": [
        ("samplePk", {"type": "integer", "format": "int64",
                      "description": "Unique identifier of this weight sample."}),
        ("sourceType", {"type": "string", "example": "INDEX_SCALE",
                        "description": "Source of the measurement, such as `INDEX_SCALE` or `MANUAL`."}),
    ],
    "UnitDTO": [
        ("unitId", {"type": "integer", "format": "int64",
                    "description": "Numeric identifier of the unit."}),
        ("factor", {"type": "number", "format": "double",
                    "description": "Conversion factor associated with the unit."}),
    ],
}

RUST_KEYWORDS = {"type", "match", "ref", "loop", "move", "self", "use", "where", "mod", "fn",
                 "impl", "struct", "enum", "trait", "in", "for", "box", "static", "const",
                 "crate", "super", "async", "await", "dyn", "final", "override", "priv",
                 "virtual", "yield", "try", "macro", "typeof", "do", "become", "gen"}

GLOSSARY = {
    "gmt": "GMT", "utc": "UTC", "hr": "heart rate", "hrv": "HRV", "spo2": "SpO2", "pk": "ID",
    "id": "ID", "ids": "IDs", "uuid": "UUID", "uuids": "UUIDs", "bmi": "BMI", "avg": "average",
    "max": "maximum", "min": "minimum", "rhr": "resting heart rate", "dto": "", "vo2": "VO2",
    "url": "URL", "bmr": "BMR", "gps": "GPS", "fit": "FIT", "ccr": "CCR", "cns": "CNS",
    "n2": "N2", "swolf": "SWOLF", "iso": "ISO", "kcal": "kilocalories",
}


def load_spec(argv):
    if len(argv) > 1:
        with open(argv[1], encoding="utf-8") as f:
            return json.load(f)
    page = urllib.request.urlopen(DOCS_URL).read().decode()
    script = re.search(r'src="(/component---src-pages-gc-developer-program-personal-swagger-docs-js-[^"]+\.js)"', page)
    bundle = urllib.request.urlopen("https://developer.garmin.com" + script.group(1)).read().decode()
    start = bundle.index("{\"openapi\"")
    end = start
    while bundle[end] != "'":
        end += 2 if bundle[end] == "\\" else 1
    literal = bundle[start:end]
    text = literal.encode("utf-8").decode("unicode_escape").encode("latin-1").decode("utf-8")
    return json.loads(text)


def ref_name(s):
    if "$ref" in s:
        return s["$ref"].split("/")[-1]
    if "allOf" in s and len(s["allOf"]) == 1 and "$ref" in s["allOf"][0]:
        return s["allOf"][0]["$ref"].split("/")[-1]
    return None


def type_name(schema):
    if schema in RENAMES:
        return RENAMES[schema]
    name = re.sub(r"(DTO|Dto)$", "", schema)
    return name.replace("SPO2", "Spo2").replace("SpO2", "Spo2")


def field_name(json_name):
    n = re.sub(r"(DTO|Dto)(?=List$|$)", "", json_name)
    for a, b in [("SpO2", "Spo2"), ("spO2", "spo2"), ("SPO2", "Spo2"), ("VO2", "Vo2"),
                 ("vO2", "vo2"), ("UUIDs", "Uuids"), ("IDs", "Ids")]:
        n = n.replace(a, b)
    n = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", n)
    n = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", n)
    n = n.lower()
    return n + "_" if n in RUST_KEYWORDS else n


def humanize(json_name):
    words = field_name(json_name).rstrip("_").split("_")
    out = [GLOSSARY.get(w, w) for w in words]
    text = " ".join(w for w in out if w)
    return text[:1].upper() + text[1:]


def string_kind(p):
    fmt, pat, ex = p.get("format"), p.get("pattern") or "", p.get("example")
    if fmt in ("date", "date-time", "time"):
        return {"date": "date", "date-time": "timestamp", "time": "time"}[fmt]
    if pat == "2022-08-10":
        return "date"
    if pat.startswith(("2022-08-10T", "^\\d{4}-\\d{2}-\\d{2}T", "^\\d{4}-\\d{2}-\\d{2} ")):
        return "timestamp"
    if isinstance(ex, str) and re.fullmatch(r"\d{4}-\d{2}-\d{2}", ex):
        return "date"
    if isinstance(ex, str) and re.match(r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}", ex):
        return "timestamp"
    return None


CHRONO_TYPES = ("NaiveDate", "NaiveDateTime", "NaiveTime", "DateTime", "FixedOffset")

# Filled in by main().
SCHEMAS = {}
MODULE_OF = {}

KIND_TYPES = {"date": "NaiveDate", "timestamp": "NaiveDateTime", "time": "NaiveTime"}


def rust_type(p):
    """Return (inner Rust type, serde helper module or None, schema refs)."""
    r = ref_name(p)
    if r:
        if r in SPECIAL:
            ty, helper = SPECIAL[r]
            return ty, helper, []
        return type_name(r), None, [r]
    t = p.get("type")
    if t == "array":
        items = p.get("items", {})
        if items.get("type") == "array" and items.get("items", {}).get("type") == "object":
            return "Vec<Vec<serde_json::Value>>", None, []
        inner, helper, refs = rust_type(items)
        assert helper in (None, "uuid") or inner == "String", (p, helper)
        if helper == "uuid":
            helper = None
        return f"Vec<{inner}>", helper, refs
    if t == "object" or (t is None and "additionalProperties" in p):
        ap = p.get("additionalProperties")
        if isinstance(ap, dict):
            inner, helper, refs = rust_type(ap)
            assert helper is None
            return f"HashMap<String, Option<{inner}>>", None, refs
        return "serde_json::Value", None, []
    if t == "string":
        kind = string_kind(p)
        if kind:
            return KIND_TYPES[kind], kind, []
        return "String", None, []
    if t == "integer":
        return ("i32" if p.get("format") == "int32" else "i64"), None, []
    if t == "number":
        return "f64", None, []
    if t == "boolean":
        return "bool", None, []
    raise ValueError(f"unsupported schema: {p}")


IDENT_RE = re.compile(
    r"(?<![\w`])("
    r"[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+"  # SCREAMING_SNAKE_CASE
    r"|_[A-Za-z0-9_]+"  # keys such as _5_1
    r"|[a-z][a-z0-9]*(?:_[a-z0-9]+)+"  # snake_case
    r"|[a-z]+[A-Z][A-Za-z0-9]*"  # camelCase
    r"|[A-Z][a-z]+[A-Z][A-Za-z0-9]*"  # PascalCase
    r")(?![\w`])"
)
PROSE_WORDS = {"SpO2", "McDonald"}


def code_idents(text):
    """Wrap identifiers in backticks, leaving existing code spans alone."""
    parts = text.split("`")
    for i in range(0, len(parts), 2):
        parts[i] = IDENT_RE.sub(lambda m: m.group(1) if m.group(1) in PROSE_WORDS else f"`{m.group(1)}`", parts[i])
    return "`".join(parts)


def doc_escape(text):
    text = text.replace("\\", "\\\\").replace("[", "\\[").replace("]", "\\]")
    text = text.replace("<", "&lt;").replace(">", "&gt;")
    text = re.sub(r"(https?://\S+)", r"<\1>", text)
    return code_idents(text)


def clean_description(text):
    text = (text or "").strip()
    text = re.sub(r"\s*iso 8601 timestamp without GMT offset or 'Z' indicator!\s*", " ", text,
                  flags=re.I).strip()
    text = re.sub(r"\s+", " ", text)
    if not text:
        return ""
    text = text[0].upper() + text[1:]
    if not text.endswith((".", "!", "?", ")")):
        text += "."
    return text


def enum_doc(values):
    vals = [f"`{v}`" for v in values]
    if len(vals) <= 30:
        return "Known values: " + ", ".join(vals) + "."
    return (f"One of {len(vals)} documented values, such as " + ", ".join(vals[:5])
            + ". New values may be added by Garmin at any time.")


def wrap_doc(text, indent):
    """Wrap a doc paragraph to ~100 columns as `///` lines."""
    prefix = " " * indent + "/// "
    width = 100 - len(prefix)
    lines, line = [], ""
    for word in text.split(" "):
        if line and len(line) + 1 + len(word) > width:
            lines.append(line)
            line = word
        else:
            line = f"{line} {word}" if line else word
    if line:
        lines.append(line)
    return [prefix + l if l else prefix.rstrip() for l in lines]


def collect_refs(schema, schemas, seen):
    for p in (schemas[schema].get("properties") or {}).values():
        _, _, refs = rust_type(p)
        for r in refs:
            if r not in seen and r not in SPECIAL and r not in SKIP:
                seen.add(r)
                collect_refs(r, schemas, seen)


def response_schema_refs(op):
    content = op["responses"].get("200", {}).get("content", {}).get("application/json")
    if not content:
        return []
    s = content["schema"]
    s = s.get("items", s)
    r = ref_name(s)
    if r in SKIP:  # unwrap list wrappers
        inner = SCHEMAS[r]["properties"]
        return [ref_name(p.get("items", p)) for p in inner.values() if ref_name(p.get("items", p))]
    return [r] if r else []


def main():
    spec = load_spec(sys.argv)
    schemas = spec["components"]["schemas"]
    for name, extra in EXTRA_FIELDS.items():
        for k, v in extra:
            schemas[name]["properties"].setdefault(k, v)
    SCHEMAS.update(schemas)

    # Assign every schema to the first module whose endpoints reference it.
    for mod, _, prefixes in MODULES:
        for path, ops in spec["paths"].items():
            if not any(path.startswith(px) for px in prefixes):
                continue
            for root in response_schema_refs(ops["get"]):
                seen = {root}
                collect_refs(root, schemas, seen)
                for s in sorted(seen):
                    MODULE_OF.setdefault(s, mod)
    unassigned = [s for s in schemas if s not in MODULE_OF and s not in SPECIAL and s not in SKIP]
    assert not unassigned, unassigned

    # Parent links for docs on nested types.
    parents = {}
    for s in MODULE_OF:
        for p in (schemas[s].get("properties") or {}).values():
            for r in rust_type(p)[2]:
                parents.setdefault(r, [])
                if s not in parents[r]:
                    parents[r].append(s)

    names = [type_name(s) for s in MODULE_OF]
    assert len(names) == len(set(names)), "type name collision"

    out_dir = os.path.join(ROOT, "src", "models")
    os.makedirs(out_dir, exist_ok=True)
    for mod, mod_doc, _ in MODULES:
        members = [s for s in schemas if MODULE_OF.get(s) == mod]
        roots = [s for s in members if s in ROOTS]
        members = roots + sorted((s for s in members if s not in ROOTS), key=type_name)
        uses = set()
        body = []
        for s in members:
            body.extend(render_struct(s, schemas[s], parents, uses))
        header = [
            "// @generated by scripts/generate_models.py from the Garmin Connect Personal API",
            "// OpenAPI spec. Do not edit by hand; edit the generator and regenerate instead.",
            "",
            f"//! {mod_doc}",
            "",
        ]
        if "HashMap" in uses:
            header += ["use std::collections::HashMap;", ""]
        chrono = sorted(u for u in uses if u in CHRONO_TYPES)
        if len(chrono) == 1:
            header.append(f"use chrono::{chrono[0]};")
        elif chrono:
            header.append("use chrono::{" + ", ".join(chrono) + "};")
        header.append("use serde::{Deserialize, Serialize};")
        header += [f"use {c};" for c in sorted(u for u in uses if u.startswith("crate::"))]
        header.append("")
        with open(os.path.join(out_dir, f"{mod}.rs"), "w", encoding="utf-8") as f:
            f.write("\n".join(header + body).rstrip() + "\n")

    write_mod_rs(out_dir)
    write_fixtures(schemas)
    print(f"generated {len(MODULE_OF)} types in {len(MODULES)} modules")


def render_struct(schema_name, schema, parents, uses):
    name = type_name(schema_name)
    lines = []
    if schema_name in STRUCT_DOCS:
        lines += wrap_doc(STRUCT_DOCS[schema_name], 0)
    else:
        desc = clean_description(schema.get("description")) or humanize(name.replace("V2", "")) + "."
        lines += wrap_doc(doc_escape(desc), 0)
    if schema_name in ROOTS:
        methods = ROOTS[schema_name]
        links = " and ".join(f"[`Client::{m}`](crate::Client::{m})" for m in methods)
        lines += ["///", f"/// Returned by {links}."]
    elif schema_name in parents:
        links = ", ".join(f"[`{type_name(p)}`](crate::models::{type_name(p)})" for p in parents[schema_name])
        lines += ["///", f"/// Part of {links}."]
    lines += [
        "#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]",
        "#[serde(default)]",
        "#[non_exhaustive]",
        f"pub struct {name} {{",
    ]
    seen = set()
    for json_name, p in (schema.get("properties") or {}).items():
        rust_name = field_name(json_name)
        assert rust_name not in seen, (schema_name, rust_name)
        seen.add(rust_name)
        override = FIELD_OVERRIDES.get((schema_name, json_name))
        if override:
            ty, helper = override
            refs = []
        else:
            ty, helper, refs = rust_type(p)
        for token in ("HashMap", *CHRONO_TYPES):
            if re.search(rf"\b{token}\b", ty):
                uses.add(token)
        for r in refs:
            if MODULE_OF.get(r) != MODULE_OF.get(schema_name):
                uses.add(f"crate::models::{type_name(r)}")
        fdesc = clean_description(p.get("description"))
        target = SCHEMAS.get(ref_name(p) or "", {})
        if not fdesc and ref_name(p) and ref_name(p) not in SPECIAL:
            fdesc = clean_description(target.get("description"))
        if not fdesc:
            fdesc = humanize(json_name) + "."
        lines += wrap_doc(doc_escape(fdesc), 4)
        enum = p.get("enum") or p.get("items", {}).get("enum")
        if enum:
            lines += ["    ///"] + wrap_doc(enum_doc(enum), 4)
        attrs = []
        if rust_name != json_name:
            attrs.append(f'rename = "{json_name}"')
        if helper:
            attrs.append(f'with = "crate::serde_helpers::{helper}"')
        if attrs:
            lines.append(f"    #[serde({', '.join(attrs)})]")
        lines.append(f"    pub {rust_name}: Option<{ty}>,")
    lines += ["}", ""]
    return lines


def write_mod_rs(out_dir):
    lines = [
        "// @generated by scripts/generate_models.py. Do not edit by hand.",
        "",
        "//! Response types returned by [`Client`](crate::Client).",
        "//!",
        "//! Every field is an [`Option`], because Garmin omits or nulls fields that do not apply",
        "//! to a user, device, or activity. All types are `#[non_exhaustive]` so that new fields",
        "//! can be added without a breaking change, implement [`Default`], and can be serialized",
        "//! back to Garmin's JSON field names with `serde`.",
        "//!",
        "//! # Dates and times",
        "//!",
        "//! - Calendar dates are [`NaiveDate`](chrono::NaiveDate).",
        "//! - Timestamps are [`NaiveDateTime`](chrono::NaiveDateTime). Garmin sends timestamps",
        "//!   without a UTC offset; the field name says which clock it uses (`..._gmt` for UTC,",
        "//!   `..._local` for the user's local time). Timestamps sent as epoch milliseconds are",
        "//!   converted to the same representation.",
        "//! - Times of day are [`NaiveTime`](chrono::NaiveTime).",
        "//!",
        "//! # Units",
        "//!",
        "//! Unless a field's documentation says otherwise, distances are in meters, durations in",
        "//! seconds, speeds in meters per second, and energy in kilocalories.",
        "",
    ]
    for mod, _, _ in MODULES:
        lines.append(f"mod {mod};")
    lines.append("")
    for mod, _, _ in MODULES:
        lines.append(f"pub use {mod}::*;")
    with open(os.path.join(out_dir, "mod.rs"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")


# ---------------------------------------------------------------------------
# Fixtures: one synthetic, fully-populated JSON document per endpoint, used by
# the integration tests to check routing and that every field deserializes.

SAMPLE = {
    "date": "2024-03-15",
    "timestamp": "2024-03-15T07:30:00.0",
    "time": "07:30:00",
    "uuid": "3f1c1f4e-2b7a-4d43-9a39-6f0a3c7e5b21",
}


def sample(p, schemas, depth):
    r = ref_name(p)
    if r:
        if r in SPECIAL:
            return SAMPLE[SPECIAL[r][1]]
        return sample_object(r, schemas, depth + 1)
    t = p.get("type")
    if t == "array":
        items = p.get("items", {})
        if items.get("type") == "array" and items.get("items", {}).get("type") == "object":
            return [[1710487800000, 42], [1710488700000, None]]
        return [sample(items, schemas, depth)] if depth < 6 else []
    if t == "object" or (t is None and "additionalProperties" in p):
        ap = p.get("additionalProperties")
        if isinstance(ap, dict):
            return {"exampleKey": sample(ap, schemas, depth), "nullKey": None}
        return {"any": "value"}
    if t == "string":
        kind = string_kind(p)
        if p.get("format") == "uuid":
            return SAMPLE["uuid"]
        if kind:
            return SAMPLE[kind]
        if p.get("enum"):
            return p["enum"][0]
        ex = p.get("example")
        return ex if isinstance(ex, str) else "text"
    if t == "integer":
        return 7
    if t == "number":
        return 1.5
    if t == "boolean":
        return True
    raise ValueError(p)


def sample_object(name, schemas, depth=0):
    out = {}
    for k, p in (schemas[name].get("properties") or {}).items():
        override = FIELD_OVERRIDES.get((name, k))
        if override:
            ty, helper = override
            out[k] = SAMPLE[helper] if helper else "2024-03-15T07:30:00-07:00"
            continue
        out[k] = sample(p, schemas, depth)
    return out


def write_fixtures(schemas):
    fixtures = {
        "activity": sample_object("ActivitySummaryDTO", schemas),
        "activity_workouts": [sample_object("ActivityWorkoutDTO", schemas)],
        "search_activities": [sample_object("SummarizedActivityDTO", schemas)],
        "heart_rate_zones": [sample_object("HeartRateZonesDTO", schemas)],
        "fitness_age": sample_object("FitnessAgeDTO", schemas),
        "weight_goals": sample_object("UserGoalsRangeDTO", schemas),
        "hrv": sample_object("HrvChartDTO", schemas),
        "hrv_summaries": {"userProfilePk": 7, "hrvSummaries": [sample_object("HrvSummaryDTO", schemas)]},
        "nutrition": sample_object("DailyNutritionSummaryDTO", schemas),
        "menstrual_cycle_summary": sample_object("MenstrualCycleSummaryDTO", schemas),
        "menstrual_cycle_day": sample_object("DetailedMenstrualCycleDayDTO", schemas),
        "sleep": sample_object("DailySleepDTO", schemas),
        "user_settings": sample_object("UserSettingsDTO", schemas),
        "daily_hydration": [sample_object("UserDailyHydrationDTO", schemas)],
        "daily_steps": [sample_object("StepsDailyStatDTO", schemas)],
        "daily_stress": [sample_object("MultiValueWellnessChartItemDTO", schemas)],
        "daily_summary": sample_object("UserDailySummaryDto", schemas),
        "daily_summaries": {"data": [sample_object("UserDailySummaryV2DTO", schemas)]},
        "weigh_ins": [sample_object("DateWeightDTO", schemas)],
        "weight_range": sample_object("WeightRangeDTO", schemas),
        "body_battery": [sample_object("BodyBatteryDailyReportDTO", schemas)],
        "daily_spo2": sample_object("DailySpO2AndAcclimationDTO", schemas),
        "daily_heart_rate": sample_object("DailyHeartRateDTO", schemas),
        "wellness_activities": [sample_object("WellnessActivitySummaryDTO", schemas)],
    }
    fixtures["sleep_summaries"] = [fixtures["sleep"]]
    out_dir = os.path.join(ROOT, "tests", "fixtures")
    os.makedirs(out_dir, exist_ok=True)
    for name, value in fixtures.items():
        with open(os.path.join(out_dir, f"{name}.json"), "w", encoding="utf-8") as f:
            json.dump(value, f, indent=2)
            f.write("\n")


if __name__ == "__main__":
    main()
