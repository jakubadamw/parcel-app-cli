use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let spec_path = "openapi.yaml";
    println!("cargo:rerun-if-changed={spec_path}");

    let yaml_content = fs::read_to_string(spec_path).expect("failed to read openapi.yaml");
    let spec: openapiv3::OpenAPI =
        serde_yaml::from_str(&yaml_content).expect("failed to parse openapi.yaml");

    let mut settings = progenitor::GenerationSettings::default();
    settings.with_interface(progenitor::InterfaceStyle::Builder);
    let mut generator = progenitor::Generator::new(&settings);

    let tokens = generator
        .generate_tokens(&spec)
        .expect("failed to generate API client");
    let ast = syn::parse2(tokens).expect("failed to parse generated tokens");
    let content = prettyplease::unparse(&ast);

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let out_path = Path::new(&out_dir).join("codegen.rs");
    fs::write(out_path, content).expect("failed to write generated code");
}
