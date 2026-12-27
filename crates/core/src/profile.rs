use crate::{ventoy, Error};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

const SCHEMA: u32 = 2;
const TARGETS: [&str; 4] = ["windows", "debian", "ubuntu", "fedora"];
const LIMIT: u64 = 256 * 1024;

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Profile {
    pub name: String,
    pub extends: Option<String>,
    pub target: Option<String>,
    pub architecture: Option<String>,
    pub computer_name: Option<String>,
    pub ui_language: Option<String>,
    pub locale: Option<String>,
    pub keyboard: Option<String>,
    pub time_zone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    let target = profile.kind();
    if !TARGETS.contains(&target) {
        return fail("target");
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
        .is_some_and(|v| v.len() > 64 || !word(v, " .()+-_/"))
    {
        return fail("time_zone");
    }
    Ok(())
}

impl Default for Set {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            profiles: Vec::new(),
        }
    }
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
        let mut set: Self = serde_json::from_slice(&raw).map_err(|e| bad(e.to_string()))?;
        if set.schema == 1 {
            set.schema = SCHEMA;
        }
        set.validate()?;
        Ok(set)
    }

    pub fn validate(&self) -> Result<(), Error> {
        if self.schema != SCHEMA {
            return Err(bad(format!("unsupported schema {}", self.schema)));
        }
        let mut names = HashSet::new();
        for profile in &self.profiles {
            check(profile)?;
            if !names.insert(profile.name.to_ascii_lowercase()) {
                return Err(bad(format!("duplicate name {}", profile.name)));
            }
        }
        for profile in &self.profiles {
            check(&self.resolve(&profile.name)?)?;
        }
        Ok(())
    }

    pub fn save(&self, file: &Path) -> Result<(), Error> {
        self.validate()?;
        let data = serde_json::to_vec_pretty(self).map_err(|e| bad(e.to_string()))?;
        if data.len() as u64 > LIMIT {
            return Err(bad("file would be over 256 KiB".into()));
        }
        let partial = file.with_extension("json.part");
        let _ = fs::remove_file(&partial);
        write_new(&partial, &data)?;
        fs::rename(partial, file)?;
        Ok(())
    }

    pub fn rename(&mut self, old: &str, new: &str) -> Result<(), Error> {
        if self
            .profiles
            .iter()
            .any(|p| p.name != old && p.name.eq_ignore_ascii_case(new))
        {
            return Err(bad(format!("duplicate name {new}")));
        }
        check(&Profile {
            name: new.into(),
            ..Profile::default()
        })?;
        for p in &mut self.profiles {
            if p.name == old {
                p.name = new.into();
            }
            if p.extends.as_deref() == Some(old) {
                p.extends = Some(new.into());
            }
        }
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<(), Error> {
        if let Some(child) = self
            .profiles
            .iter()
            .find(|p| p.extends.as_deref() == Some(name))
        {
            return Err(bad(format!("{} extends {name}", child.name)));
        }
        self.profiles.retain(|p| p.name != name);
        Ok(())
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
            if let (Some(a), Some(b)) = (&out.target, &p.target) {
                if a != b {
                    return Err(bad(format!("{name}: cannot extend a {b} profile")));
                }
            }
            out.target = out.target.or_else(|| p.target.clone());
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

impl Profile {
    pub fn kind(&self) -> &str {
        self.target.as_deref().unwrap_or("windows")
    }

    pub fn extension(&self) -> &'static str {
        match self.kind() {
            "debian" | "fedora" => "cfg",
            "ubuntu" => "yaml",
            _ => "xml",
        }
    }
}

pub fn answer(p: &Profile) -> Result<String, Error> {
    check(p)?;
    if p.kind() == "windows" {
        windows(p)
    } else {
        linux(p)
    }
}

fn linux(p: &Profile) -> Result<String, Error> {
    let fail = |reason: &str| Err(bad(format!("{}: {reason}", p.name)));
    if p.architecture.is_some() || p.ui_language.is_some() {
        return fail("architecture and display language apply to Windows only");
    }
    let locale = match p.locale.as_deref().map(|v| v.split_once('-')) {
        None => None,
        Some(Some((l, r))) if word(l, "") && word(r, "") => Some(format!("{l}_{r}.UTF-8")),
        Some(_) => return fail("locale must look like en-US"),
    };
    let keyboard = p.keyboard.as_deref();
    if keyboard.is_some_and(|k| k.len() > 3 || !k.bytes().all(|b| b.is_ascii_lowercase())) {
        return fail("keyboard must be a layout code such as us");
    }
    let zone = p.time_zone.as_deref();
    if zone.is_some_and(|z| z.contains(' ')) {
        return fail("time zone must be an IANA name such as Africa/Cairo");
    }
    let host = p.computer_name.as_deref();
    let kind = p.kind();
    if kind == "ubuntu" && host.is_some() {
        return fail("Ubuntu sets the computer name together with the account");
    }
    if locale.is_none() && keyboard.is_none() && zone.is_none() && host.is_none() {
        return fail("sets nothing");
    }
    let line = |value: Option<&str>, before: &str, after: &str| {
        value.map_or_else(String::new, |v| format!("{before}{v}{after}\n"))
    };
    let locale = locale.as_deref();
    let variant = match keyboard {
        Some("de") => Some("German"),
        Some("us") => Some("English (US)"),
        _ => None,
    };
    Ok(match kind {
        "debian" => format!(
            "#_preseed_V1\n{}{}{}{}{}",
            line(locale, "d-i debian-installer/locale string ", ""),
            line(keyboard, "d-i keyboard-configuration/xkb-keymap select ", ""),
            line(variant, "d-i keyboard-configuration/variant select ", ""),
            line(host, "d-i netcfg/hostname string ", ""),
            line(zone, "d-i time/zone string ", ""),
        ),
        "fedora" => format!(
            "graphical\n{}{}{}{}",
            line(locale, "lang ", ""),
            line(keyboard, "keyboard --xlayouts='", "'"),
            line(zone, "timezone ", ""),
            line(host, "network --hostname=", ""),
        ),
        _ => format!(
            "#cloud-config\nautoinstall:\n  version: 1\n  interactive-sections:\n    - \"*\"\n{}{}{}",
            line(locale, "  locale: \"", "\""),
            line(keyboard, "  keyboard:\n    layout: \"", "\""),
            line(zone, "  timezone: \"", "\""),
        ),
    })
}

fn windows(p: &Profile) -> Result<String, Error> {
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

fn write_new(file: &Path, data: &[u8]) -> Result<(), Error> {
    let mut output = OpenOptions::new().write(true).create_new(true).open(file)?;
    output.write_all(data)?;
    output.sync_all()?;
    Ok(())
}

pub fn attach(drive: &Path, image: &str, profile: &Profile) -> Result<String, Error> {
    let text = answer(profile)?;
    ventoy::require(drive, image)?;
    let folder = drive.join("ventoy").join("script");
    fs::create_dir_all(&folder)?;
    let name = format!("bootloom-{}.{}", profile.name, profile.extension());
    let file = folder.join(&name);
    let old = file
        .symlink_metadata()
        .is_ok()
        .then(|| fs::read(&file))
        .transpose()?;
    if old.as_deref() != Some(text.as_bytes()) {
        if let Some(old) = &old {
            let backup = (1..1000)
                .map(|n| folder.join(format!("{name}.bak-{n}")))
                .find(|p| p.symlink_metadata().is_err())
                .ok_or_else(|| bad(format!("too many backups of {name}")))?;
            write_new(&backup, old)?;
        }
        let partial = folder.join(format!("{name}.part"));
        let _ = fs::remove_file(&partial);
        write_new(&partial, text.as_bytes())?;
        fs::rename(partial, &file)?;
    }
    let created = old.is_none();
    let path = format!("/ventoy/script/{name}");
    if let Err(e) = ventoy::set_template(drive, image, &path, true) {
        if created {
            let _ = fs::remove_file(&file);
        }
        return Err(e);
    }
    Ok(path)
}
