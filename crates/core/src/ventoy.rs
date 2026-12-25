use crate::Error;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

const LIMIT: u64 = 1024 * 1024;
const TYPES: [&str; 6] = ["iso", "wim", "img", "vhd", "vhdx", "efi"];

#[derive(Debug, Serialize)]
pub struct Image {
    pub path: String,
    pub bytes: u64,
    pub alias: Option<String>,
    pub templates: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Drive {
    pub images: Vec<Image>,
    pub sections: Vec<String>,
    pub warnings: Vec<String>,
}

fn invalid(reason: &str) -> Error {
    Error::Config(reason.into())
}

type Loaded = Option<(Vec<u8>, Map<String, Value>)>;

fn read(root: &Path) -> Result<Loaded, Error> {
    let file = root.join("ventoy").join("ventoy.json");
    let Ok(meta) = file.symlink_metadata() else {
        return Ok(None);
    };
    if !meta.is_file() || meta.len() > LIMIT {
        return Err(invalid("not a regular file under 1 MiB"));
    }
    let mut raw = Vec::new();
    fs::File::open(file)?.take(LIMIT).read_to_end(&mut raw)?;
    let text = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&raw);
    let map = serde_json::from_slice(text).map_err(|e| Error::Config(e.to_string()))?;
    Ok(Some((raw, map)))
}

fn walk(dir: &Path, prefix: &str, depth: u8, drive: &mut Drive) -> Result<(), Error> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let Ok(name) = entry.file_name().into_string() else {
            drive.warnings.push("Skipped a non-UTF-8 name".into());
            continue;
        };
        let path = format!("{prefix}/{name}");
        if drive.images.len() >= 500 {
            break;
        }
        if kind.is_dir() {
            let hidden = name.starts_with(['.', '$'])
                || name == "System Volume Information"
                || (depth == 0 && name.eq_ignore_ascii_case("ventoy"));
            if !hidden && depth < 6 && walk(&entry.path(), &path, depth + 1, drive).is_err() {
                drive.warnings.push(format!("Could not read {path}"));
            }
        } else if kind.is_file()
            && !name.starts_with('.')
            && Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| TYPES.iter().any(|t| e.eq_ignore_ascii_case(t)))
        {
            drive.images.push(Image {
                path,
                bytes: entry.metadata()?.len(),
                alias: None,
                templates: Vec::new(),
            });
        }
    }
    Ok(())
}

pub fn scan(root: &Path) -> Result<Drive, Error> {
    let mut drive = Drive {
        images: Vec::new(),
        sections: Vec::new(),
        warnings: Vec::new(),
    };
    walk(root, "", 0, &mut drive)?;
    drive.images.sort_by(|a, b| a.path.cmp(&b.path));
    let config = match read(root) {
        Ok(config) => config,
        Err(e) => {
            drive.warnings.push(e.to_string());
            None
        }
    };
    let Some((_, map)) = config else {
        return Ok(drive);
    };
    for (key, value) in &map {
        drive.sections.push(key.clone());
        if key.starts_with("menu_alias_") {
            drive
                .warnings
                .push(format!("{key} overrides menu_alias in that boot mode"));
        }
        for item in value.as_array().into_iter().flatten() {
            let Some(image) = item.get("image").and_then(Value::as_str) else {
                continue;
            };
            if image.contains('*') {
                continue;
            }
            if !root.join(image.trim_start_matches('/')).is_file() {
                drive
                    .warnings
                    .push(format!("{key} points to a missing file: {image}"));
            }
            if key.starts_with("auto_install") {
                let templates: Vec<&str> = match item.get("template") {
                    Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect(),
                    other => other.and_then(Value::as_str).into_iter().collect(),
                };
                if key == "auto_install" {
                    if let Some(found) = drive.images.iter_mut().find(|i| i.path == image) {
                        found.templates = templates.iter().map(|t| t.to_string()).collect();
                    }
                }
                for template in templates {
                    if !root.join(template.trim_start_matches('/')).is_file() {
                        drive
                            .warnings
                            .push(format!("{key} template is missing: {template}"));
                    }
                }
            }
            if key == "menu_alias" {
                if let Some(found) = drive.images.iter_mut().find(|i| i.path == image) {
                    found.alias = item.get("alias").and_then(Value::as_str).map(Into::into);
                }
            }
        }
    }
    Ok(drive)
}

pub(crate) fn require(root: &Path, image: &str) -> Result<(), Error> {
    if !scan(root)?.images.iter().any(|i| i.path == image) {
        return Err(invalid("that image is not on the drive"));
    }
    Ok(())
}

type Parts = (Option<Vec<u8>>, Map<String, Value>);

fn load(root: &Path) -> Result<Parts, Error> {
    Ok(match read(root)? {
        Some((raw, map)) => (Some(raw), map),
        None => (None, Map::new()),
    })
}

fn section<'a>(map: &'a mut Map<String, Value>, key: &str) -> Result<&'a mut Vec<Value>, Error> {
    map.entry(key)
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| Error::Config(format!("{key} is not a list")))
}

fn matches(item: &Value, image: &str) -> bool {
    item.get("image").and_then(Value::as_str) == Some(image)
}

pub fn set_alias(root: &Path, image: &str, alias: &str) -> Result<(), Error> {
    require(root, image)?;
    let (old, mut map) = load(root)?;
    let list = section(&mut map, "menu_alias")?;
    list.retain(|item| !matches(item, image));
    if !alias.trim().is_empty() {
        list.push(json!({"image": image, "alias": alias.trim()}));
    }
    save(root, old, &map)
}

pub fn set_template(root: &Path, image: &str, template: &str, on: bool) -> Result<(), Error> {
    require(root, image)?;
    let (old, mut map) = load(root)?;
    let list = section(&mut map, "auto_install")?;
    let found = list.iter().position(|item| matches(item, image));
    let mut templates = match found.and_then(|i| list[i].get("template")) {
        Some(Value::Array(items)) => items.clone(),
        Some(value @ Value::String(_)) => vec![value.clone()],
        None => Vec::new(),
        Some(_) => return Err(invalid("auto_install template has an unknown form")),
    };
    let present = templates.iter().any(|t| t.as_str() == Some(template));
    if present == on {
        return Ok(());
    }
    if on {
        templates.push(template.into());
    } else {
        templates.retain(|t| t.as_str() != Some(template));
    }
    match found {
        Some(i) if templates.is_empty() => {
            list.remove(i);
        }
        Some(i) => {
            list[i]["template"] = templates.into();
            if let Some(entry) = list[i].as_object_mut() {
                if !on {
                    entry.remove("autosel");
                }
            }
        }
        None => list.push(json!({"image": image, "template": templates})),
    }
    save(root, old, &map)
}

fn save(root: &Path, old: Option<Vec<u8>>, map: &Map<String, Value>) -> Result<(), Error> {
    let folder = root.join("ventoy");
    fs::create_dir_all(&folder)?;
    let create = |name: &str, data: &[u8]| -> Result<(), Error> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(folder.join(name))?;
        file.write_all(data)?;
        file.sync_all()?;
        Ok(())
    };
    if let Some(old) = old {
        let name = (1..1000)
            .map(|n| format!("ventoy.json.bak-{n}"))
            .find(|name| folder.join(name).symlink_metadata().is_err())
            .ok_or_else(|| invalid("too many backups in the ventoy folder"))?;
        create(&name, &old)?;
    }
    let data = serde_json::to_vec_pretty(map).map_err(|e| Error::Config(e.to_string()))?;
    let partial = "ventoy.json.bootloom-part";
    let result = create(partial, &data).and_then(|()| {
        fs::rename(folder.join(partial), folder.join("ventoy.json")).map_err(Error::from)
    });
    if result.is_err() {
        let _ = fs::remove_file(folder.join(partial));
    }
    result
}
