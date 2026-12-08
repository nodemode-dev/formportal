use serde_json::Value;

pub const FIELD: &str = "packages";
pub const KINDS: [&str; 1] = ["flatpak"];

fn releases(product: &mut Value, each: &mut dyn FnMut(&mut Value)) {
    let Some(channels) = product.get_mut("channels").and_then(Value::as_object_mut) else { return };
    for release in channels.values_mut() {
        each(release);
        if let Some(history) = release.get_mut("history").and_then(Value::as_array_mut) {
            for older in history {
                each(older);
            }
        }
    }
}

fn every_release(catalog: &mut Value, each: &mut dyn FnMut(&mut Value)) {
    let Some(products) = catalog.get_mut("products").and_then(Value::as_array_mut) else { return };
    for product in products {
        releases(product, each);
    }
}

fn kind_of(artifact: &Value) -> &str {
    artifact.get("kind").and_then(Value::as_str).unwrap_or("")
}

pub fn fold(catalog: &mut Value) {
    every_release(catalog, &mut |release| {
        let Some(object) = release.as_object_mut() else { return };
        let Some(Value::Array(packages)) = object.remove(FIELD) else { return };
        let known: Vec<Value> = packages.into_iter().filter(|p| KINDS.contains(&kind_of(p))).collect();
        if let Some(Value::Array(artifacts)) = object.get_mut("artifacts") {
            artifacts.extend(known);
        }
    });
}

pub fn unfold(catalog: &mut Value) {
    every_release(catalog, &mut |release| {
        let Some(object) = release.as_object_mut() else { return };
        let Some(Value::Array(artifacts)) = object.get_mut("artifacts") else { return };
        let (moved, kept): (Vec<Value>, Vec<Value>) = std::mem::take(artifacts).into_iter().partition(|a| KINDS.contains(&kind_of(a)));
        *artifacts = kept;
        if !moved.is_empty() {
            object.insert(FIELD.to_string(), Value::Array(moved));
        }
    });
}

pub fn flatpak_app_id(head: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(head);
    let valid = |id: &str| id.split('.').count() >= 3 && id.split('.').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'));
    if let Some(at) = text.find("[Application]") {
        for line in text[at..].lines().skip(1).take(12) {
            if let Some(id) = line.trim().strip_prefix("name=") {
                let id = id.trim();
                if valid(id) {
                    return Some(id.to_string());
                }
            }
        }
    }
    let mut rest = text.as_ref();
    while let Some(at) = rest.find("app/") {
        rest = &rest[at + 4..];
        let id: String = rest.chars().take_while(|c| *c != '/').collect();
        let after = &rest[id.len()..];
        if valid(&id) && (after.starts_with("/x86_64/") || after.starts_with("/aarch64/")) {
            return Some(id);
        }
    }
    None
}
