use std::{error::Error, process::{Command, Stdio}};

use eframe::egui::TextBuffer;

pub fn hash(original: String) -> Result<String, Box<dyn Error>> {
    let mut echo_cmd = Command::new("echo").arg(original).stdout(Stdio::piped()).spawn()?;
    let echo_res = echo_cmd.stdout.take().ok_or("empty domain out")?;

    let hash_cmd = Command::new("openssl")
        .arg("dgst")
        .arg("-sha256")
        .stdin(Stdio::from(echo_res))
        .stdout(Stdio::piped())
        .spawn()?;

    let hash_out = hash_cmd.wait_with_output()?;
    let mut hash_str = String::from_utf8_lossy(&hash_out.stdout).take();

    echo_cmd.wait()?;

    hash_str.find(' ').inspect(|index| {
        hash_str.drain(..=index);
    });

    Ok(hash_str)
}
