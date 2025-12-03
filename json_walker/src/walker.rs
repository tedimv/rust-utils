pub struct JsonWalker {
    pub json_val: serde_json::Value,
}

#[derive(Debug)]
pub enum PathSegment {
    Named(String),
    Indexed(usize),
}

pub trait ToJsonPath {
    fn to_json_path(&self) -> Vec<PathSegment>;
}

impl<T> ToJsonPath for T
where
    T: ToString,
{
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
    pub fn get<P>(&self, path: P) -> Result<serde_json::Value, String>
    where
        P: ToJsonPath,
    {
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

    pub fn set<P>(&mut self, path: P, new_value: serde_json::Value) -> Result<(), String>
    where
        P: ToJsonPath,
    {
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
