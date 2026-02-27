#[crabtime::function]
fn generate_carrier_enum(_: ()) {
    use heck::ToPascalCase as _;
    use itertools::Itertools as _;
    use std::collections::BTreeMap;

    let json_parsed: BTreeMap<String, String> = {
        let manifest_dir = crate::crabtime::WORKSPACE_PATH;
        let json_path =
            std::path::Path::new(&manifest_dir).join("parcel-app-client/supported_carriers.json");
        let json_bytes = std::fs::read(&json_path).expect("failed to read supported_carriers.json");
        serde_json::from_slice(&json_bytes).expect("failed to parse supported_carriers.json")
    };

    let carrier_variants = json_parsed
        .into_iter()
        .map(|(carrier_code, carrier_name)| {
            let mut variant_name = carrier_name.to_pascal_case();
            if variant_name.starts_with(|c: char| c.is_ascii_digit()) {
                variant_name = format!("_{variant_name}");
            }
            (variant_name, (carrier_code, carrier_name))
        })
        .collect::<BTreeMap<_, _>>();

    let variant_names = carrier_variants.keys().join(",\n");

    let from_str_arms = carrier_variants
        .iter()
        .map(|(variant_name, (carrier_code, _carrier_name))| {
            format!(r#""{carrier_code}" => Ok(Self::{variant_name})"#)
        })
        .join(",\n");

    let code_arms = carrier_variants
        .iter()
        .map(|(variant_name, (carrier_code, _carrier_name))| {
            format!(r#"Self::{variant_name} => "{carrier_code}""#)
        })
        .join(",\n");

    let name_arms = carrier_variants
        .iter()
        .map(|(variant_name, (_carrier_code, carrier_name))| {
            let escaped = carrier_name.replace('"', "\\\"");
            format!(r#"Self::{variant_name} => "{escaped}""#)
        })
        .join(",\n");

    crabtime::output! {
        #[derive(Clone, Copy, PartialEq, Eq, Debug, strum::EnumIter, clap::ValueEnum)]
        pub enum Carrier {
            {{variant_names}}
        }

        impl std::str::FromStr for Carrier {
            type Err = ();

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    {{from_str_arms}},
                    _ => Err(())
                }
            }
        }

        impl Carrier {
            pub fn code(self) -> &'static str {
                match self {
                    {{code_arms}}
                }
            }

            pub fn human_readable(self) -> &'static str {
                match self {
                    {{name_arms}}
                }
            }
        }
    }
}

generate_carrier_enum!();

impl Carrier {
    pub fn guess_from_str(input: &str) -> Option<Carrier> {
        use strsim::levenshtein;
        use strum::IntoEnumIterator as _;

        Carrier::iter()
            .filter(|carrier| {
                carrier.code() == input || levenshtein(input, carrier.human_readable()) <= 2
            })
            .min_by_key(|carrier| levenshtein(input, carrier.human_readable()))
    }
}
