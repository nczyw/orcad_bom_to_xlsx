// build.rs
use chrono::{Local, Datelike, Timelike};
use std::{env, process::Command};
fn main() {
    let now = Local::now();
    let year = now.year();
    let time = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}",
        now.year(),
        now.month(),
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
        now.offset().to_string()
    );

    // 短Hash
    let shash = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .map(|o| String::from_utf8(o.stdout).unwrap())
        .unwrap_or_else(|_| "unknown".to_string())
        .trim()
        .to_string();
    println!("cargo:rustc-env=BUILD_SHASH={}",shash);
    // 长Hash
    let lhash = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .map(|o| String::from_utf8(o.stdout).unwrap())
        .unwrap_or_else(|_| "unknown".to_string())
        .trim()
        .to_string();
    println!("cargo:rustc-env=BUILD_LHASH={}",lhash);

    // 程序名称
    let program_name = env::var("CARGO_PKG_NAME").unwrap();
    println!("cargo:rustc-env=BUILD_NAME={}",program_name);


    // 程序版本
    let program_version = format!("V:{}-{}",env::var("CARGO_PKG_VERSION").unwrap(),shash);
    println!("cargo:rustc-env=BUILD_VERSION={}",program_version);

    // 作者
    let author = "WenJun";
    println!("cargo:rustc-env=BUILD_AUTHOR={}",author);

    // 编译时间
    println!("cargo:rustc-env=BUILD_TIME={}",time);

    // 短关于
    let program_short_about = format!("Convert OrCAD BOM file to Excel spreadsheet");
    println!("cargo:rustc-env=BUILD_ABOUT={}",program_short_about);

    //版权
    let program_copyright = format!("Copyright (c) 2025-{} {}. All rights reserved.", year, author);
    println!("cargo:rustc-env=BUILD_COPYRIGHT={}",program_copyright);


    // 当 build.rs 本身或其它依赖文件改变时重新运行 build.rs
    println!("cargo:rerun-if-changed=build.rs");
}


