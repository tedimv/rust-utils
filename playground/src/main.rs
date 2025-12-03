use std::fs::read_to_string;

use json_walker::walker::JsonWalker;
use serde_json::json;

fn main() {
    let data = read_to_string("C:\\p\\_rust\\cli\\exampleData.json").expect("Failed to read file");
    let obj: serde_json::Value = serde_json::from_str(&data).expect("Failed to parse JSON");

    let mut walker = JsonWalker { json_val: obj };

    let before = walker.get("thoughts.0.topic").unwrap();
    walker.set("thoughts.0.topic", json!("tester")).unwrap();
    let after = walker.get("thoughts.0.topic").unwrap();

    dbg!(before);
    dbg!(after);
}
