use daw_app::{
    midi::export::{export_preview, write_midi},
    project_file::{MAX_PROJECT_BYTES, decode_project},
};
use std::{collections::HashSet, error::Error, fs::File, io::Read, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
pub fn run(command: &str, args: &[String]) -> Result<()> {
    let mut project = None;
    let mut output = None;
    let mut allow = false;
    let mut seen = HashSet::new();
    let mut i = 0;
    while i < args.len() {
        let key = args[i].as_str();
        if !seen.insert(key) {
            return Err("Duplicate MIDI export option".into());
        }
        if key == "--allow-tempo-rounding" && command == "export-midi" {
            allow = true;
            i += 1;
            continue;
        }
        let value = args
            .get(i + 1)
            .filter(|s| !s.trim().is_empty())
            .ok_or("MIDI export option requires a nonempty value")?;
        match (key, command) {
            ("--project", _) => project = Some(PathBuf::from(value)),
            ("--output", "export-midi") => output = Some(PathBuf::from(value)),
            _ => return Err("Unknown MIDI export option".into()),
        }
        i += 2;
    }
    let path = project.ok_or("MIDI export requires --project PATH")?;
    if command == "export-midi" && output.is_none() {
        return Err("export-midi requires --output NEW.mid".into());
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take((MAX_PROJECT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    // Composition-only: decode/validate JSON without accessing unrelated WAV assets.
    let project = decode_project(&bytes)?;
    if command == "midi-export-preview" {
        println!(
            "{}",
            serde_json::to_string_pretty(&export_preview(&project))?
        );
    } else {
        let report = write_midi(&project, &output.unwrap(), allow)?;
        println!("{}", serde_json::to_string_pretty(&report)?);
    }
    Ok(())
}
