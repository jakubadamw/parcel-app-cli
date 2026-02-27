use anyhow::Result;
use strum::IntoEnumIterator as _;

pub fn run(output_format: &crate::OutputFormat) -> Result<()> {
    use crate::Carrier;

    if *output_format == crate::OutputFormat::Json {
        let entries: Vec<serde_json::Value> = Carrier::iter()
            .map(|carrier| {
                serde_json::json!({
                    "code": carrier.code(),
                    "name": carrier.human_readable(),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&entries)?);
        return Ok(());
    }

    let mut table = prettytable::Table::new();
    table.set_titles(prettytable::row!["Code", "Name"]);
    for carrier in Carrier::iter() {
        table.add_row(prettytable::row![carrier.code(), carrier.human_readable()]);
    }
    table.printstd();
    Ok(())
}
