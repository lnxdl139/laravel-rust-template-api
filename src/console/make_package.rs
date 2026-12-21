use std::fmt::Write as _;
use std::path::PathBuf;

use laravel::config::Section;
use laravel::console::{Console, command};

use crate::config::auth::AppSettings;

/// Scaffold a local workspace crate in packages/{kebab-name}.
#[command("make:package")]
pub async fn make_package(
    /// Package name, e.g. sms-gateway or `PaymentGateway`
    name: String,
    /// Package type: basic or integration
    #[arg(long = "type", default_value = "basic")]
    package_type: String,
    /// Vendor namespace override (default: `app.short_name`)
    #[arg(long)]
    namespace: Option<String>,
    app_settings: Section<AppSettings>,
    console: &mut Console,
) -> laravel::Result<()> {
    let valid_name = is_valid_name(&name);
    if !valid_name {
        console.error("The name must start with a letter and contain only letters, digits, spaces, \"-\" or \"_\".");
        return Err(std::io::Error::other("invalid package name").into());
    }

    if package_type != "basic" && package_type != "integration" {
        console.error("The type must be \"basic\" or \"integration\".");
        return Err(std::io::Error::other("invalid package type").into());
    }

    let vendor_ns = namespace
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            app_settings
                .short_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or("App");

    if !is_valid_namespace(vendor_ns) {
        console.error("The vendor namespace must be a StudlyCase word; set APP_SHORT_NAME or pass --namespace.");
        return Err(std::io::Error::other("invalid vendor namespace").into());
    }

    let kebab = to_kebab(&name);
    let snake = kebab.replace('-', "_");
    let studly = to_studly(&name);
    let env_prefix = snake.to_ascii_uppercase();
    let vendor_slug = vendor_slug(vendor_ns);

    let package_dir = PathBuf::from("packages").join(&kebab);
    if package_dir.exists() {
        console.error(format!("Package [packages/{kebab}] already exists."));
        return Err(std::io::Error::other("package already exists").into());
    }

    let src_dir = package_dir.join("src");
    std::fs::create_dir_all(&src_dir)?;

    let cargo_toml = format!(
        "[package]\nname = \"{vendor_slug}-{kebab}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nlaravel-rust = \"0.3.0\"\n"
    );
    std::fs::write(package_dir.join("Cargo.toml"), cargo_toml)?;

    let mut lib_rs = format!("//! {studly} local package.\n\npub const NAME: &str = \"{kebab}\";\n");
    if package_type == "integration" {
        let _ = write!(
            lib_rs,
            "\npub mod config {{\n    use laravel::config::Section;\n\n    #[derive(Debug, Clone, Section)]\n    pub struct {studly}Settings {{\n        #[env(\"{env_prefix}_BASE_URL\")]\n        pub base_url: Option<String>,\n\n        #[env(\"{env_prefix}_TOKEN\")]\n        pub token: Option<String>,\n    }}\n}}\n"
        );
    }
    std::fs::write(src_dir.join("lib.rs"), lib_rs)?;

    console.success(format!(
        "{} package [packages/{kebab}] created (crate `{vendor_slug}-{kebab}`).",
        if package_type == "integration" {
            "Integration"
        } else {
            "Basic"
        }
    ));

    Ok(())
}

fn is_valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic() && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
}

fn is_valid_namespace(ns: &str) -> bool {
    let mut chars = ns.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic() && chars.all(|c| c.is_ascii_alphanumeric())
}

fn words(name: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();

    for ch in name.chars() {
        if matches!(ch, ' ' | '-' | '_') {
            if !current.is_empty() {
                result.push(std::mem::take(&mut current));
            }
            continue;
        }
        if ch.is_ascii_uppercase()
            && current
                .chars()
                .last()
                .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            result.push(std::mem::take(&mut current));
        }
        current.push(ch);
    }

    if !current.is_empty() {
        result.push(current);
    }
    result
}

fn to_kebab(name: &str) -> String {
    words(name)
        .into_iter()
        .map(|w| w.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

fn to_studly(name: &str) -> String {
    words(name)
        .into_iter()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str().to_ascii_lowercase()),
                None => String::new(),
            }
        })
        .collect::<String>()
}

fn vendor_slug(ns: &str) -> String {
    to_kebab(ns)
}
