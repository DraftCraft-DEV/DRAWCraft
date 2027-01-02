//! DRAWCraft: native files save under the `.drawcraft` name as VectorCraft files of the current
//! version, which the format crate reads as current files, and they reopen in DRAWCraft as current
//! files (not converted).

use serde_json::{Value, json};

use crate::*;

#[test]
fn native_files_save_as_drawcraft_and_open_as_current() {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 100, "height": 100})).unwrap();
    s.execute("shape.rectangle", &json!({"x": 10, "y": 10, "width": 20, "height": 10})).unwrap();
    let saved = s.execute("document.save", &json!({"compress": false})).unwrap();
    // Save suggests the `.drawcraft` name.
    let name = saved["name"].as_str().unwrap();
    assert!(name.ends_with(".drawcraft"), "{name}");
    let bytes = vectorcraft_format::base64_decode(saved["dataBase64"].as_str().unwrap()).unwrap();
    // The format crate reads it as a current file, not an old `.drawcraft` one.
    let (_, info) = vectorcraft_format::load_info(&bytes).unwrap();
    assert!(!info.is_old());
    // The generator keeps upstream's name and version first, which readers parse (Twist angles).
    let head: Value = serde_json::from_slice(vectorcraft_format::json_part(&bytes)).unwrap();
    let generator = head["generator"].as_str().unwrap();
    assert!(generator.contains("DRAWCraft"), "{generator}");
    assert!(vectorcraft_doc::twist::written_clockwise(Some(generator)), "{generator}");
    // Opened under the `.drawcraft` name, it isn't an old file: Save writes it back in place.
    let mut o = Session::new();
    o.execute("document.open", &json!({"name": "Poster.drawcraft", "dataBase64": saved["dataBase64"]})).unwrap();
    assert!(!o.doc().unwrap().converted);
}
