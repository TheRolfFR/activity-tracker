use chrono::{Duration, Local, Datelike, NaiveDate, TimeDelta};
use icu::{
    datetime::{fieldsets::{YMD, E}, input::Date, DateTimeFormatter},
    locale::Locale,
};

pub(crate) fn today() -> String {
    (|| -> Result<String, Box<dyn std::error::Error>> {
        let locale: Locale = sys_locale::get_locale()
            .unwrap_or_else(|| "en-US".to_string())
            .parse()?;

        let today = Local::now().date_naive();
        let date = Date::try_new_iso(
            today.year(),
            today.month() as u8,
            today.day() as u8,
        )?;

        let date_formatter = DateTimeFormatter::try_new(locale.into(), YMD::long())?;
        Ok(format!("{}", date_formatter.format(&date)))
    })().unwrap_or(String::new())
}

/// Formate un TimeDelta en "HH:mm
pub(crate) fn format_duration(opt_delta: Option<TimeDelta>) -> String {
    match opt_delta {
        Some(delta) => {
            let total = delta.num_minutes(); // tronc vers zéro
            let abs = total.abs();
            format!(
                "{:02}h{:02}",
                abs / 60,
                abs % 60,
            )
        },
        None => "-h--".to_string()
    }
}

pub(crate) fn weekdays() -> [String; 5] {
    (|| -> Result<[String; 5], Box<dyn std::error::Error>> {
        let locale: Locale = sys_locale::get_locale()
            .unwrap_or_else(|| "en-US".to_string())
            .parse()?;


       let formatter = DateTimeFormatter::try_new(locale.into(), E::long())?;
       let monday = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

       let mut weekdays: [String; 5] = Default::default();

       weekdays
           .iter_mut().enumerate()
           .for_each(|(offset, wd)| {
               let day = monday + Duration::days(offset as i64);
               let date = Date::try_new_iso(
                   day.year(),
                   day.month() as u8,
                   day.day() as u8,
               )
               .expect("valid date");

               let mut s = formatter.format(&date).to_string();
               *wd = format!("{}{s}", s.remove(0).to_uppercase());
           });
       Ok(weekdays)
    })().unwrap_or_default()
}
