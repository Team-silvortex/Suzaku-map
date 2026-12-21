//! Built only as an example of the pinned upstream schema in a temporary
//! export. Keep the SDK and its exact Serde versions outside Suzaku's crate.
use leselang_interface_schema::Interface;
use serde_json::Value;
use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines().map(Result::unwrap);
    let interface = Interface::from_json(&lines.next().unwrap()).unwrap();
    let operations: Value = serde_json::from_str(&lines.next().unwrap()).unwrap();
    let tasks: Value = serde_json::from_str(&lines.next().unwrap()).unwrap();
    assert!(lines.next().is_none());
    interface
        .validate_bindings(&operations["operations"].to_string())
        .unwrap();
    let catalog = interface.catalog().unwrap();
    assert_eq!(serde_json::to_value(&catalog).unwrap(), tasks);
    for task in catalog.tasks {
        task.validate_arguments(&[]).unwrap();
        let source = interface.source(&task.id).unwrap();
        println!("{}", serde_json::to_string(&(task.id, source)).unwrap());
    }
}
