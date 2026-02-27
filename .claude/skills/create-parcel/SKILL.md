---
name: create-parcel
description: Creates a new parcel entry in the Parcel app. Use when the user wants to start tracking a new parcel. Requires a tracking number, carrier code, and description.
disable-model-invocation: true
argument-hint: "[tracking-number] [carrier-code] [description]"
---

Add a new delivery to the Parcel app using the `parcel-app-client` CLI.

## Required information

You need three values. Extract them from `$ARGUMENTS` if provided; otherwise ask the user for any that are missing before proceeding.

1. **Tracking number** — the parcel's tracking number as issued by the carrier.
2. **Carrier code** — the short identifier for the carrier (e.g. `ups`, `fedex`, `usps`, `dhl`). A full list is at https://api.parcel.app/external/supported_carriers.json.
3. **Description** — a short human-readable label (e.g. "Blue jacket from ASOS").

## Steps

Once you have all three values, run:

```bash
parcel-app-client \
  --output-format json \
  add \
  --tracking-number <TRACKING_NUMBER> \
  --carrier-code <CARRIER_CODE> \
  --description "<DESCRIPTION>"
```

Parse the JSON response:
- `"success": true` — tell the user the delivery was added, echoing the tracking number and description back.
- `"success": false` — report the `error_message` and suggest the user double-check the carrier code and tracking number.
