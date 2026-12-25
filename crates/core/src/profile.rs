use crate::{ventoy, Error};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

const SCHEMA: u32 = 1;
const LIMIT: u64 = 256 * 1024;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Profile {
    pub name: String,
    pub extends: Option<String>,
    pub architecture: Option<String>,
    pub computer_name: Option<String>,
    pub ui_language: Option<String>,
    pub locale: Option<String>,
    pub keyboard: Option<String>,
    pub time_zone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    pub schema: u32,
    pub profiles: Vec<Profile>,
}

fn bad(reason: String) -> Error {
    Error::Profile(reason)
}

fn word(value: &str, extra: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

fn check(profile: &Profile) -> Result<(), Error> {
    let fail = |field: &str| Err(bad(format!("{}: invalid {field}", profile.name)));
    if profile.name.len() > 40 || !word(&profile.name, "-_") {
        return fail("name");
    }
    if let Some(value) = &profile.architecture {
        if !["amd64", "arm64"].contains(&value.as_str()) {
            return fail("architecture");
        }
    }
    if let Some(value) = &profile.computer_name {
        if value.len() > 15
            || !word(value, "-")
            || value.starts_with('-')
            || value.ends_with('-')
            || value.bytes().all(|b| b.is_ascii_digit())
        {
            return fail("computer_name");
        }
    }
    for (field, value) in [
        ("ui_language", &profile.ui_language),
        ("locale", &profile.locale),
        ("keyboard", &profile.keyboard),
    ] {
        if value
            .as_ref()
            .is_some_and(|v| v.len() > 32 || !word(v, "-:"))
        {
            return fail(field);
        }
    }
    if profile
        .time_zone
        .as_ref()
        .is_some_and(|v| v.len() > 64 || !word(v, " .()+-_"))
    {
        return fail("time_zone");
    }
    Ok(())
}

impl Set {
    pub fn load(file: &Path) -> Result<Self, Error> {
        let mut raw = Vec::new();
        fs::File::open(file)?
            .take(LIMIT + 1)
            .read_to_end(&mut raw)?;
        if raw.len() as u64 > LIMIT {
            return Err(bad("file is over 256 KiB".into()));
        }
        let set: Self = serde_json::from_slice(&raw).map_err(|e| bad(e.to_string()))?;
        if set.schema != SCHEMA {
            return Err(bad(format!("unsupported schema {}", set.schema)));
        }
        let mut names = HashSet::new();
        for profile in &set.profiles {
            check(profile)?;
            if !names.insert(profile.name.to_ascii_lowercase()) {
                return Err(bad(format!("duplicate name {}", profile.name)));
            }
        }
        for profile in &set.profiles {
            set.resolve(&profile.name)?;
        }
        Ok(set)
    }

    pub fn resolve(&self, name: &str) -> Result<Profile, Error> {
        let mut seen = HashSet::new();
        let mut next = Some(name);
        let mut out = Profile {
            name: name.into(),
            ..Profile::default()
        };
        while let Some(current) = next {
            if !seen.insert(current) {
                return Err(bad(format!("inheritance cycle at {current}")));
            }
            let p = self
                .profiles
                .iter()
                .find(|p| p.name == current)
                .ok_or_else(|| bad(format!("no profile named {current}")))?;
            out.architecture = out.architecture.or_else(|| p.architecture.clone());
            out.computer_name = out.computer_name.or_else(|| p.computer_name.clone());
            out.ui_language = out.ui_language.or_else(|| p.ui_language.clone());
            out.locale = out.locale.or_else(|| p.locale.clone());
            out.keyboard = out.keyboard.or_else(|| p.keyboard.clone());
            out.time_zone = out.time_zone.or_else(|| p.time_zone.clone());
            next = p.extends.as_deref();
        }
        Ok(out)
    }
}

fn tags(pairs: &[(&str, &Option<String>)]) -> String {
    pairs
        .iter()
        .filter_map(|(tag, value)| {
            value
                .as_ref()
                .map(|v| format!("      <{tag}>{v}</{tag}>\n"))
        })
        .collect()
}

fn component(name: &str, architecture: &str, body: &str) -> String {
    format!(
        "    <component name=\"{name}\" processorArchitecture=\"{architecture}\" publicKeyToken=\"31bf3856ad364e35\" language=\"neutral\" versionScope=\"nonSxS\">\n{body}    </component>\n"
    )
}

pub fn windows_answer(p: &Profile) -> Result<String, Error> {
    check(p)?;
    let arch = p.architecture.as_deref().unwrap_or("amd64");
    let language = [
        ("InputLocale", &p.keyboard),
        ("SystemLocale", &p.locale),
        ("UILanguage", &p.ui_language),
        ("UserLocale", &p.locale),
    ];
    let mut setup = tags(&language);
    if let Some(v) = &p.ui_language {
        setup = format!(
            "      <SetupUILanguage>\n        <UILanguage>{v}</UILanguage>\n      </SetupUILanguage>\n{setup}"
        );
    }
    let shell = tags(&[
        ("ComputerName", &p.computer_name),
        ("TimeZone", &p.time_zone),
    ]);
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<unattend xmlns=\"urn:schemas-microsoft-com:unattend\">\n",
    );
    for (pass, name, body) in [
        (
            "windowsPE",
            "Microsoft-Windows-International-Core-WinPE",
            setup,
        ),
        ("specialize", "Microsoft-Windows-Shell-Setup", shell),
        (
            "oobeSystem",
            "Microsoft-Windows-International-Core",
            tags(&language),
        ),
    ] {
        if !body.is_empty() {
            xml += &format!(
                "  <settings pass=\"{pass}\">\n{}  </settings>\n",
                component(name, arch, &body)
            );
        }
    }
    if !xml.contains("<settings") {
        return Err(bad(format!("{} sets nothing", p.name)));
    }
    Ok(xml + "</unattend>\n")
}

pub fn attach(drive: &Path, image: &str, profile: &Profile) -> Result<String, Error> {
    let xml = windows_answer(profile)?;
    ventoy::require(drive, image)?;
    let folder = drive.join("ventoy").join("script");
    fs::create_dir_all(&folder)?;
    let name = format!("bootloom-{}.xml", profile.name);
    let file = folder.join(&name);
    let created = file.symlink_metadata().is_err();
    if !created {
        if fs::read(&file)? != xml.as_bytes() {
            return Err(bad(format!(
                "ventoy/script/{name} exists with other content; rename the profile or remove the file"
            )));
        }
    } else {
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)?;
        output.write_all(xml.as_bytes())?;
        output.sync_all()?;
    }
    let path = format!("/ventoy/script/{name}");
    if let Err(e) = ventoy::set_template(drive, image, &path, true) {
        if created {
            let _ = fs::remove_file(&file);
        }
        return Err(e);
    }
    Ok(path)
}
