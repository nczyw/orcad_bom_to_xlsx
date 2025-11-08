use chrono::{Local, Datelike};

fn main() {
    let now = Local::now();
    let date = format!("{:04}{:02}{:02}", now.year(), now.month(), now.day());
    println!("cargo:rustc-env=BUILD_DATE={}", date);
}
