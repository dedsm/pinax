use serde_json::Value;

pub struct Sheet(pub Value);

pub struct Part {
    pub name: String,
    pub holds: Vec<String>,
}

fn each(of: &Value) -> impl Iterator<Item = &Value> {
    of.as_array().into_iter().flatten()
}

fn is_a_list(piece: &Value) -> bool {
    ["list", "topics", "steps"].iter().any(|kind| piece["is"] == *kind)
}

fn is_a_section(piece: &Value) -> bool {
    piece["is"] == "heading" && piece["level"].as_u64() < Some(3)
}

fn put(said: &mut String, pieces: &Value) {
    for piece in each(pieces) {
        let stands_alone = !["text", "code", "page", "nowhere", "stress", "strong", "struck", "outside", "fresh"]
            .iter()
            .any(|kind| piece["is"] == *kind);
        said.push_str(if stands_alone { " " } else { "" });
        said.push_str(piece["text"].as_str().unwrap_or_default());
        put(said, &piece["holds"]);
        said.push_str(piece["carried"].as_str().map(|since| format!(" {since}")).as_deref().unwrap_or_default());
        said.push_str(if stands_alone { " " } else { "" });
    }
}

pub fn words(pieces: &Value) -> String {
    let mut said = String::new();
    put(&mut said, pieces);
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Sheet {
    pub fn facts(&self) -> Vec<String> {
        each(&self.0["facts"]).map(|fact| words(&fact["said"])).collect()
    }

    pub fn parts(&self) -> Vec<Part> {
        let mut parts: Vec<Part> = Vec::new();
        let talking = &self.0["talking"];
        for (at, piece) in each(&self.0["body"]).map(Some).chain([None]).enumerate() {
            if talking["at"].as_u64() == Some(at as u64) {
                if talking["since"].is_object() {
                    parts.push(Part { name: "Since you last met".to_owned(), holds: Vec::new() });
                }
                if each(&talking["between"]).next().is_some() {
                    let named = |side: &Value| side["name"].as_str().unwrap_or_default().to_owned();
                    let sides = each(&talking["between"]).map(named).collect();
                    parts.push(Part { name: "Between you".to_owned(), holds: sides });
                }
            }
            let Some(piece) = piece else { break };
            if is_a_section(piece) {
                parts.push(Part { name: words(&piece["holds"]), holds: Vec::new() });
            } else if let Some(part) = parts.last_mut() {
                let one = Value::from(vec![piece.clone()]);
                let items = if is_a_list(piece) { each(&piece["holds"]) } else { each(&one) };
                part.holds.extend(items.map(|item| words(&Value::from(vec![item.clone()]))));
            }
        }
        parts
    }

    pub fn names(&self) -> Vec<String> {
        self.parts().into_iter().map(|part| part.name).collect()
    }

    #[track_caller]
    pub fn under(&self, name: &str) -> Vec<String> {
        let found = self.parts().into_iter().find(|part| part.name == name);
        found.unwrap_or_else(|| panic!("no part {name:?} in {:?}", self.names())).holds
    }
}
