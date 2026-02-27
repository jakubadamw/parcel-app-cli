use parcel_app_api_client::types::DeliveryStatusCode;
use ratatui::style::Color;

/// Returns a human-readable label for a delivery status code.
pub fn status_label(status_code: &DeliveryStatusCode) -> &'static str {
    match **status_code {
        0 => "Completed",
        1 => "Frozen",
        2 => "In Transit",
        3 => "Pickup",
        4 => "Out for Delivery",
        5 => "Not Found",
        6 => "Failed Attempt",
        7 => "Exception",
        8 => "Info Received",
        _ => "Unknown",
    }
}

/// Returns a color corresponding to a delivery status code.
pub fn status_color(status_code: &DeliveryStatusCode) -> Color {
    match **status_code {
        0 => Color::Green,
        1 => Color::DarkGray,
        2 => Color::Blue,
        3 => Color::Cyan,
        4 => Color::Yellow,
        5 => Color::Red,
        6 => Color::Red,
        7 => Color::Magenta,
        8 => Color::White,
        _ => Color::Reset,
    }
}
