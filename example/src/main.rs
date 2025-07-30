fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_path: String = std::env::args().skip(1).take(1).collect();
    let file = std::fs::read_to_string(&file_path)?;

    let output_path = std::path::Path::new(&file_path);
    let output_filename = output_path.file_stem().ok_or("could not get filename")?;
    let mut output = output_filename
        .to_str()
        .ok_or("could not get filename")?
        .to_string();
    output.push_str(".mp4");

    let scene = interpreter_lua::from_str(&file)?;
    println!("Scene generated");
    let mut player = engine::player::ForwardPlayer::new(&scene);

    let mut exporter = exporter_tinyskia::ExporterTinySkia::new(&mut player);
    exporter.export(&output)?;

    return Ok(());
}
