use std::time::Duration;

const MIN_SECS: u64 = 60;
const HOUR_SECS: u64 = MIN_SECS*60;
const DAY_SECS: u64 = HOUR_SECS*24;


pub fn duration_to_string(duration: &Duration) -> String {
    fn append_time_segment(s: &mut String, amount: u64, ident: &str) {
        if amount == 0 { return }

        if s.len() > 0 {
            s.push_str(", ");
        }


        let mut ident = String::from(ident);
        if amount > 1 {
            ident.push('s');
        }

        if amount > 1 {}
        s.push_str(&format!("{amount} {ident}"));
    }

    let mut secs = duration.as_secs();
    let days = secs / DAY_SECS;
    secs = secs % DAY_SECS;
    let hours = secs / HOUR_SECS;
    secs = secs % HOUR_SECS;
    let minutes = secs / MIN_SECS;
    secs = secs % MIN_SECS;

    let mut s = String::with_capacity(128);
    append_time_segment(&mut s, days, "day");
    append_time_segment(&mut s, hours, "hour");
    append_time_segment(&mut s, minutes, "minute");
    append_time_segment(&mut s, secs, "second");

    s
}
