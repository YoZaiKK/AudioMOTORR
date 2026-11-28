use daw_app::{Application, midi::MidiImportOptions};
use std::{collections::HashSet, error::Error, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
pub fn run(command: &str, args: &[String]) -> Result<()> {
    let mut input = None;
    let mut output = None;
    let mut parts: Option<Vec<u16>> = None;
    let mut allow_lossy = false;
    let mut seen = HashSet::new();
    let mut i = 0;
    while i < args.len() {
        let key = args[i].as_str();
        if !seen.insert(key) {
            return Err("Duplicate MIDI option".into());
        }
        if key == "--allow-lossy" && command == "import-midi" {
            allow_lossy = true;
            i += 1;
            continue;
        }
        let value = args.get(i + 1).ok_or("MIDI option requires a value")?;
        match key {
            "--input" => input = Some(PathBuf::from(value)),
            "--output" if command == "import-midi" => output = Some(PathBuf::from(value)),
            "--parts" if command == "import-midi" => {
                parts = Some(
                    value
                        .split(',')
                        .map(str::parse)
                        .collect::<std::result::Result<Vec<_>, _>>()?,
                )
            }
            _ => return Err(format!("Unknown MIDI option: {key}").into()),
        }
        i += 2;
    }
    let input = input.ok_or("MIDI requires --input PATH")?;
    // Validate required output/selection before reading input.
    if command == "import-midi"
        && (output.is_none() || parts.as_ref().is_none_or(|p| p.is_empty() || p.len() > 4))
    {
        return Err(
            "import-midi requires --output NEW_PROJECT.json --parts ID[,ID...] (1..4)".into(),
        );
    }
    let mut app = Application::new()?;
    let preview = app.preview_midi(&input)?;
    if command == "midi-preview" {
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(());
    }
    let parts = parts.unwrap();
    let count = parts.len();
    app.import_midi(&MidiImportOptions {
        preview_id: preview.id,
        parts,
        allow_lossy,
    })?;
    let output = output.unwrap();
    app.save_project(&output, false)?;
    println!(
        "import-midi OK: parts={count}, bpm={}, bars={}, output={}",
        preview.bpm,
        app.get_piano_roll().bars(),
        output.display()
    );
    Ok(())
}
