use anyhow::{Context, Result, bail};
use dialoguer::Input;
use strum::IntoEnumIterator as _;

use crate::Carrier;

pub async fn run(
    client: &parcel_app_api_client::Client,
    tracking_number: Option<String>,
    carrier_string: Option<String>,
    description: Option<String>,
    output_format: crate::OutputFormat,
) -> Result<()> {
    // When JSON output is requested, all fields must be supplied as flags to
    // avoid interactive prompts corrupting the JSON stream.
    if output_format == crate::OutputFormat::Json
        && (tracking_number.is_none() || carrier_string.is_none() || description.is_none())
    {
        bail!(
            "All of --tracking-number, --carrier-code, and --description must be provided \
             when using --output-format json."
        );
    }

    // For each field, use the CLI argument if provided; otherwise prompt interactively.
    let tracking_number = match tracking_number {
        Some(value) => value,
        None => Input::new()
            .with_prompt("Tracking number")
            .interact_text()
            .context("Failed to read tracking number")?,
    };

    let carrier = carrier_string
        .and_then(|carrier_string| Carrier::guess_from_str(&carrier_string))
        .or_else(|| {
            if output_format == crate::OutputFormat::Json {
                return None;
            }
            let carriers: Vec<Carrier> = Carrier::iter().collect();
            let items: Vec<String> = carriers
                .iter()
                .map(|carrier| format!("{} ({})", carrier.human_readable(), carrier.code()))
                .collect();
            let index = dialoguer::FuzzySelect::new()
                .with_prompt("Carrier")
                .items(&items)
                .interact()
                .ok()?;
            Some(carriers[index])
        })
        .ok_or_else(|| anyhow::format_err!("Failed to select carrier"))?;

    let description = match description {
        Some(value) => value,
        None => Input::new()
            .with_prompt("Description")
            .interact_text()
            .context("Failed to read description")?,
    };

    let response = match client
        .add_delivery()
        .body_map(|body| {
            body.tracking_number(tracking_number)
                .carrier_code(carrier.code())
                .description(description)
        })
        .send()
        .await
    {
        Ok(response) => response.into_inner(),
        Err(error) => bail!("{}", parcel_app_api_client::friendly_error_message(&error)),
    };

    if output_format == crate::OutputFormat::Json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }

    if response.success {
        println!("Delivery added successfully.");
    } else {
        let message = response
            .error_message
            .unwrap_or_else(|| "Unknown error".to_string());
        bail!("{message}");
    }

    Ok(())
}
