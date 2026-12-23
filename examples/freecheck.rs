use hishell::{Command, ConfigKey, ConfigValue, Direction, Engine, FocusCommand, Metrics, ViewRequest, ViewSpec, Viewport};
use std::path::Path;

fn req() -> ViewRequest {
	ViewRequest {
		viewport: Viewport { width: 500.0, height: 270.0, horizontal_scrollbar: 0.0, vertical_scrollbar: 0.0 },
		metrics: Metrics { grid_unit: 8.0, small_spacing: 4.0, medium_spacing: 8.0, large_spacing: 16.0, label_height: 18.0 },
	}
}

fn main() {
	let root = Path::new("/tmp/opencode/freefolder");
	let _ = std::fs::remove_dir_all(root);
	std::fs::create_dir_all(root).unwrap();
	let dir = std::fs::read_to_string("/tmp/opencode/home.directory").unwrap();
	let line = dir.lines().find(|l| l.starts_with("FreePlacementPositions")).unwrap();
	let json = line.split_once('=').unwrap().1.trim();
	let map: serde_json::Value = serde_json::from_str(json).unwrap();
	for (name, pos) in map.as_object().unwrap() {
		let p = root.join(name);
		if name == "sdcard" || name == "save" || name == "Applications" || name == "Pictures" || name == "PSP" || name == "sdcard" {
			std::fs::create_dir_all(&p).unwrap();
		} else {
			std::fs::write(&p, b"x").unwrap();
		}
		println!("{name} @ {pos:?}");
	}
	std::fs::write(root.join(".directory"), dir.replace("ShowLabels = false", "ShowLabels = false")).unwrap();
	let mut engine = Engine::open(root).unwrap();
	for (key, value) in [
		(ConfigKey::ViewMode, ConfigValue::Str("GRID".into())),
		(ConfigKey::GridMode, ConfigValue::Str("LINES".into())),
		(ConfigKey::Lines, ConfigValue::Int(4)),
		(ConfigKey::ScrollDirection, ConfigValue::Str("HORIZONTAL".into())),
		(ConfigKey::Sort, ConfigValue::Str("FREE".into())),
		(ConfigKey::ShowLabels, ConfigValue::Bool(false)),
	] { let _ = engine.dispatch(Command::SetConfig { key, value }); }
	let view = engine.view(req());
	if let ViewSpec::Folder(v) = &view {
		println!("extent={:?} mode={:?} sort={:?}", v.grid_extent, v.mode, v.sort.key);
		println!("focus initial item={:?} cursor={:?}", v.focus.item, v.focus.cursor);
		for (i, s) in v.slots.iter().take(8).enumerate() {
			let it = engine.item(s.item).unwrap();
			println!("slot {i}: {:?} cell={:?} orderpos", it.name, s.cell);
		}
	}
	let out = engine.dispatch(Command::Focus(FocusCommand::First)).unwrap();
	let _ = out;
	for i in 0..6 {
		let it = engine.focus().and_then(|id| engine.item(id)).map(|x| x.name.clone());
		println!("after First+{i}: focus={:?} cursor={:?}", it, engine.focus_state().cursor());
		if let ViewSpec::Folder(v) = engine.view(req()) {
			if let Some(cur) = v.focus.cursor { println!("  view cursor={cur:?}"); }
		}
		let _ = engine.view(req());
		let _ = engine.dispatch(Command::Focus(FocusCommand::Move(Direction::Right))).unwrap();
	}
}
