use minijinja::value::Value;
use minijinja::{Environment, Error, ErrorKind};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use time::OffsetDateTime;
use time::format_description::modifier::{
    CalendarYearFullExtendedRange, CalendarYearLastTwo, Day, Hour12, Hour24, Minute, MonthLong,
    MonthNumerical, MonthShort, OffsetHour, OffsetMinute, Period, Second, WeekdayLong,
    WeekdayShort,
};
use time::format_description::well_known::Rfc3339;
use time::format_description::{Component, OwnedFormatItem};

use crate::utils::xml_escape;

static FORMAT_CACHE: LazyLock<Mutex<HashMap<String, Vec<OwnedFormatItem>>>> = LazyLock::new(|| {
    let mut cache = HashMap::new();
    if let Ok(items) = translate_strftime_uncached("%Y-%m-%d") {
        cache.insert("%Y-%m-%d".to_string(), items);
    }
    if let Ok(items) = translate_strftime_uncached("%H:%M:%S") {
        cache.insert("%H:%M:%S".to_string(), items);
    }
    if let Ok(items) = translate_strftime_uncached("%H:%M") {
        cache.insert("%H:%M".to_string(), items);
    }
    Mutex::new(cache)
});

pub fn register(env: &mut Environment<'static>) -> Result<(), Error> {
    env.add_filter("format_date", format_date);
    env.add_filter("xml_escape", xml_escape_filter);
    Ok(())
}

/// Escape a value for XML text or attributes. Values marked safe (such as
/// `base_url`) are escaped too; the result is marked safe so it is not escaped
/// twice by an autoescaping template.
fn xml_escape_filter(value: Value) -> Value {
    let escaped = match value.as_str() {
        Some(text) => xml_escape(text),
        None if value.is_undefined() || value.is_none() => String::new(),
        None => xml_escape(&value.to_string()),
    };
    Value::from_safe_string(escaped)
}

fn format_date(value: Value, format: String) -> Result<Value, Error> {
    let raw = match value.as_str() {
        Some(text) if !text.trim().is_empty() => text,
        Some(_) => return Ok(Value::from("")),
        None => {
            return Err(Error::new(
                ErrorKind::InvalidOperation,
                "format_date filter expects a string input",
            ));
        }
    };

    let datetime = OffsetDateTime::parse(raw, &Rfc3339).map_err(|err| {
        Error::new(
            ErrorKind::InvalidOperation,
            format!(
                "format_date filter requires RFC3339 datetime strings (e.g. post.date_iso); got '{raw}': {err}"
            ),
        )
    })?;

    let format_items = translate_strftime(&format)?;
    let formatted = datetime.format(&format_items).map_err(|err| {
        Error::new(
            ErrorKind::InvalidOperation,
            format!("failed to format datetime: {err}"),
        )
    })?;

    Ok(Value::from(formatted))
}

fn translate_strftime(format: &str) -> Result<Vec<OwnedFormatItem>, Error> {
    {
        let cache = FORMAT_CACHE.lock().unwrap();
        if let Some(cached) = cache.get(format) {
            return Ok(cached.clone());
        }
    }
    let items = translate_strftime_uncached(format)?;
    FORMAT_CACHE
        .lock()
        .unwrap()
        .insert(format.to_string(), items.clone());
    Ok(items)
}

fn translate_strftime_uncached(format: &str) -> Result<Vec<OwnedFormatItem>, Error> {
    use OwnedFormatItem as Item;

    let mut items = Vec::new();
    let mut literal = String::new();
    let mut chars = format.chars().peekable();

    let flush_literal = |items: &mut Vec<Item>, buf: &mut String| {
        if !buf.is_empty() {
            let data = std::mem::take(buf).into_boxed_str();
            items.push(Item::StringLiteral(data));
        }
    };

    while let Some(ch) = chars.next() {
        if ch == '%' {
            let Some(code) = chars.next() else {
                return Err(Error::new(
                    ErrorKind::InvalidOperation,
                    "format_date filter received a dangling '%'",
                ));
            };

            flush_literal(&mut items, &mut literal);

            match code {
                '%' => literal.push('%'),
                'Y' => items.push(
                    Component::CalendarYearFullExtendedRange(
                        CalendarYearFullExtendedRange::default(),
                    )
                    .into(),
                ),
                'y' => items
                    .push(Component::CalendarYearLastTwo(CalendarYearLastTwo::default()).into()),
                'm' => items.push(Component::MonthNumerical(MonthNumerical::default()).into()),
                'b' => items.push(Component::MonthShort(MonthShort::default()).into()),
                'B' => items.push(Component::MonthLong(MonthLong::default()).into()),
                'd' => items.push(Component::Day(Day::default()).into()),
                'H' => items.push(Component::Hour24(Hour24::default()).into()),
                'I' => items.push(Component::Hour12(Hour12::default()).into()),
                'M' => items.push(Component::Minute(Minute::default()).into()),
                'S' => items.push(Component::Second(Second::default()).into()),
                'a' => items.push(Component::WeekdayShort(WeekdayShort::default()).into()),
                'A' => items.push(Component::WeekdayLong(WeekdayLong::default()).into()),
                'p' => {
                    let mut period = Period::default();
                    period.is_uppercase = true;
                    items.push(Component::Period(period).into());
                }
                'P' => {
                    let mut period = Period::default();
                    period.is_uppercase = false;
                    items.push(Component::Period(period).into());
                }
                'R' => {
                    // Inline %H:%M to avoid recursion
                    items.push(Component::Hour24(Hour24::default()).into());
                    literal.push(':');
                    flush_literal(&mut items, &mut literal);
                    items.push(Component::Minute(Minute::default()).into());
                }
                'T' => {
                    // Inline %H:%M:%S to avoid recursion
                    items.push(Component::Hour24(Hour24::default()).into());
                    literal.push(':');
                    flush_literal(&mut items, &mut literal);
                    items.push(Component::Minute(Minute::default()).into());
                    literal.push(':');
                    flush_literal(&mut items, &mut literal);
                    items.push(Component::Second(Second::default()).into());
                }
                'F' => {
                    // Inline %Y-%m-%d to avoid recursion
                    items.push(
                        Component::CalendarYearFullExtendedRange(
                            CalendarYearFullExtendedRange::default(),
                        )
                        .into(),
                    );
                    literal.push('-');
                    flush_literal(&mut items, &mut literal);
                    items.push(Component::MonthNumerical(MonthNumerical::default()).into());
                    literal.push('-');
                    flush_literal(&mut items, &mut literal);
                    items.push(Component::Day(Day::default()).into());
                }
                'z' => {
                    let mut hour = OffsetHour::default();
                    hour.sign_is_mandatory = true;
                    items.push(Component::OffsetHour(hour).into());
                    items.push(Component::OffsetMinute(OffsetMinute::default()).into());
                }
                'Z' => {
                    return Err(Error::new(
                        ErrorKind::InvalidOperation,
                        "format_date filter does not support %Z timezone names",
                    ));
                }
                other => {
                    return Err(Error::new(
                        ErrorKind::InvalidOperation,
                        format!("format_date filter does not support %{other}"),
                    ));
                }
            }
        } else {
            literal.push(ch);
        }
    }

    flush_literal(&mut items, &mut literal);
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_escape_filter_escapes_ordinary_and_safe_values() {
        let raw = Value::from("<a href=\"x\">Tom & 'Jerry'</a> café");
        assert_eq!(
            xml_escape_filter(raw).as_str().unwrap(),
            "&lt;a href=&quot;x&quot;&gt;Tom &amp; &apos;Jerry&apos;&lt;/a&gt; café"
        );
        let safe = Value::from_safe_string("https://example.com/?a=1&b=2".to_string());
        assert_eq!(
            xml_escape_filter(safe).as_str().unwrap(),
            "https://example.com/?a=1&amp;b=2"
        );
        assert_eq!(xml_escape_filter(Value::from(42)).as_str().unwrap(), "42");
        assert_eq!(xml_escape_filter(Value::UNDEFINED).as_str().unwrap(), "");
    }

    #[test]
    fn xml_escape_filter_output_is_not_escaped_twice() {
        let mut env = Environment::new();
        register(&mut env).unwrap();
        env.add_template("page.html", "{{ value | xml_escape }}")
            .unwrap();
        let rendered = env
            .get_template("page.html")
            .unwrap()
            .render(minijinja::context! { value => "A & B" })
            .unwrap();
        assert_eq!(rendered, "A &amp; B");
    }

    #[test]
    fn formats_rfc3339_datetime() {
        let value = Value::from("2025-10-01T12:08:00+02:00");
        let rendered = format_date(value, "%Y-%m-%d".to_string()).unwrap();
        assert_eq!(rendered.as_str().unwrap(), "2025-10-01");
    }

    #[test]
    fn formats_using_common_strftime_tokens() {
        let value = Value::from("2025-10-01T12:08:00+02:00");
        let rendered = format_date(value, "%a, %d %B %Y %H:%M".to_string()).unwrap();
        assert_eq!(rendered.as_str().unwrap(), "Wed, 01 October 2025 12:08");
    }

    #[test]
    fn formats_every_supported_strftime_token() {
        let format = "%Y|%y|%m|%b|%B|%d|%H|%I|%M|%S|%a|%A|%p|%P|%R|%T|%F|%z|%%|ώρα";
        for (input, expected) in [
            (
                "2025-03-05T00:08:09+02:00",
                "2025|25|03|Mar|March|05|00|12|08|09|Wed|Wednesday|AM|am|00:08|00:08:09|2025-03-05|+0200|%|ώρα",
            ),
            (
                "0987-11-30T15:04:05-03:30",
                "0987|87|11|Nov|November|30|15|03|04|05|Fri|Friday|PM|pm|15:04|15:04:05|0987-11-30|-0330|%|ώρα",
            ),
        ] {
            let rendered = format_date(Value::from(input), format.to_string()).unwrap();
            assert_eq!(rendered.as_str().unwrap(), expected);
        }
    }

    #[test]
    fn rejects_non_string_value() {
        let value = Value::from(42);
        let err = format_date(value, "%Y".to_string()).unwrap_err();
        assert!(matches!(err.kind(), ErrorKind::InvalidOperation));
    }

    #[test]
    fn rejects_non_rfc3339_input() {
        let value = Value::from("not-a-date");
        let err = format_date(value, "%Y".to_string()).unwrap_err();
        assert!(matches!(err.kind(), ErrorKind::InvalidOperation));
    }
}
