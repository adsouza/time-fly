use timefly_flow::replay::{Event, replay};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let events: Vec<Event> = serde_json::from_reader(std::io::stdin().lock())?;
    serde_json::to_writer_pretty(std::io::stdout().lock(), &replay(&events))?;
    println!();
    Ok(())
}
