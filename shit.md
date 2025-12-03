use std::fs::read_to_string;

use serde_json::json;

// use serde_json::{Value, json};

struct JsonWalker {
    json_val: serde_json::Value,
}

#[derive(Debug)]
enum PathSegment {
    Named(String),
    Indexed(usize),
}

trait ToJsonPath {
    fn to_json_path(&self) -> Vec<PathSegment>;
}

impl<T: ToString> ToJsonPath for T {
    fn to_json_path(&self) -> Vec<PathSegment> {
        self.to_string()
            .split(".")
            .map(|segment| {
                segment
                    .parse::<usize>()
                    .map(|idx| PathSegment::Indexed(idx))
                    .unwrap_or(PathSegment::Named(segment.to_string()))
            })
            .collect()
    }
}

impl JsonWalker {
    fn get(&self, path: impl ToJsonPath) -> Result<serde_json::Value, String> {
        path.to_json_path()
            .iter()
            .fold(Ok(&self.json_val), |acc, next_node_path| {
                let acc_unwrapped = match acc {
                    Ok(curr_node_value_ref) => curr_node_value_ref,
                    Err(msg) => return Err(msg),
                };

                let next_node = match next_node_path {
                    PathSegment::Indexed(idx) => acc_unwrapped.get(idx),
                    PathSegment::Named(name) => acc_unwrapped.get(name),
                };

                match next_node {
                    Some(val) => Ok(val),
                    None => Err(format!("NOT_FOUND: 123")),
                }
            })
            .map(|valref| valref.clone())
    }

    fn set(&mut self, path: impl ToJsonPath, new_value: serde_json::Value) -> Result<(), String> {
        let json_path = path.to_json_path();
        if json_path.len() == 0 {
            return Err(String::from("empty path"));
        }

        let mut obj_ref = &mut self.json_val;
        for (i, path_seg) in json_path.iter().enumerate() {
            let next_floor = match path_seg {
                PathSegment::Indexed(idx) => obj_ref.get_mut(idx),
                PathSegment::Named(name) => obj_ref.get_mut(name),
            };

            let next_floor = next_floor.ok_or(String::from("NOT FOUND"))?;
            if i == json_path.len() - 1 {
                *next_floor = new_value;
                break;
            }

            obj_ref = next_floor;
        }

        Ok(())
    }
}

fn main() {
    let data = read_to_string("C:\\p\\_rust\\cli\\exampleData.json").expect("Failed to read file");
    // let other_data = String::from("Hello, world!");
    let obj: serde_json::Value = serde_json::from_str(&data).expect("Failed to parse JSON");

    let mut walker = JsonWalker { json_val: obj };

    let priority = walker.get("thoughts.0.topic").unwrap();
    dbg!(priority);

    walker.set("thoughts.0.topic", json!("tester")).unwrap();
    let priority = walker.get("thoughts.0.topic").unwrap();
    dbg!(priority);
}
