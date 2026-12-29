//! The date and the time where the person is.

use crawrad_note::note;

#[note("clock-today")]
pub fn today() -> String {
    crawrad_os::clock::local_date()
}

#[note("clock-time-of-day")]
pub fn time_of_day() -> String {
    crawrad_os::clock::local_hh_mm_ss()
}
