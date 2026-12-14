//! View layout: how a folder or a single file is displayed.

use std::path::PathBuf;

use crate::config::Config;
use crate::item::ItemId;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
	pub width: f64,
	pub height: f64,
}

impl Size {
	pub fn new(width: f64, height: f64) -> Self {
		Self { width, height }
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
	pub x: f64,
	pub y: f64,
	pub width: f64,
	pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewport {
	pub width: f64,
	pub height: f64,
	pub horizontal_scrollbar: f64,
	pub vertical_scrollbar: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
	pub grid_unit: f64,
	pub small_spacing: f64,
	pub medium_spacing: f64,
	pub large_spacing: f64,
	pub label_height: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct ViewRequest {
	pub viewport: Viewport,
	pub metrics: Metrics,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GridMode {
	#[default]
	Lines,
	Size,
}

impl GridMode {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Lines => "LINES",
			Self::Size => "SIZE",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"LINES" => Some(Self::Lines),
			"SIZE" => Some(Self::Size),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HorizontalAlign {
	#[default]
	Fill,
	Left,
	Center,
	Right,
}

impl HorizontalAlign {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Fill => "FILL",
			Self::Left => "LEFT",
			Self::Center => "CENTER",
			Self::Right => "RIGHT",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"FILL" => Some(Self::Fill),
			"LEFT" => Some(Self::Left),
			"CENTER" => Some(Self::Center),
			"RIGHT" => Some(Self::Right),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum VerticalAlign {
	Fill,
	#[default]
	Top,
	Center,
	Bottom,
}

impl VerticalAlign {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Fill => "FILL",
			Self::Top => "TOP",
			Self::Center => "CENTER",
			Self::Bottom => "BOTTOM",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"FILL" => Some(Self::Fill),
			"TOP" => Some(Self::Top),
			"CENTER" => Some(Self::Center),
			"BOTTOM" => Some(Self::Bottom),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ViewMode {
	#[default]
	Grid,
	List,
}

impl ViewMode {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Grid => "GRID",
			Self::List => "LIST",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"GRID" => Some(Self::Grid),
			"LIST" => Some(Self::List),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LabelText {
	#[default]
	Title,
	Filename,
}

impl LabelText {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Title => "TITLE",
			Self::Filename => "FILENAME",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"TITLE" => Some(Self::Title),
			"FILENAME" => Some(Self::Filename),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SortKey {
	#[default]
	Newest,
	Oldest,
	Alphabetical,
	Free,
}

impl SortKey {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Newest => "NEWEST",
			Self::Oldest => "OLDEST",
			Self::Alphabetical => "ALPHABETICAL",
			Self::Free => "FREE",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"NEWEST" => Some(Self::Newest),
			"OLDEST" => Some(Self::Oldest),
			"ALPHABETICAL" => Some(Self::Alphabetical),
			"FREE" => Some(Self::Free),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SortDateMode {
	#[default]
	Modified,
	Created,
	Accessed,
}

impl SortDateMode {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Modified => "MODIFIED",
			Self::Created => "CREATED",
			Self::Accessed => "ACCESSED",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"MODIFIED" => Some(Self::Modified),
			"CREATED" => Some(Self::Created),
			"ACCESSED" => Some(Self::Accessed),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SortAlphaMode {
	#[default]
	Titles,
	Filenames,
}

impl SortAlphaMode {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Titles => "TITLES",
			Self::Filenames => "FILENAMES",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"TITLES" => Some(Self::Titles),
			"FILENAMES" => Some(Self::Filenames),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GroupMode {
	#[default]
	None,
	Date,
	Letters,
	Type,
	Custom,
}

impl GroupMode {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::None => "NONE",
			Self::Date => "DATE",
			Self::Letters => "LETTERS",
			Self::Type => "TYPE",
			Self::Custom => "CUSTOM",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"NONE" => Some(Self::None),
			"DATE" => Some(Self::Date),
			"LETTERS" => Some(Self::Letters),
			"TYPE" => Some(Self::Type),
			"CUSTOM" => Some(Self::Custom),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RadioOnly {
	#[default]
	All,
	Directories,
	Files,
}

impl RadioOnly {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::All => "ALL",
			Self::Directories => "DIRECTORIES",
			Self::Files => "FILES",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"ALL" => Some(Self::All),
			"DIRECTORIES" => Some(Self::Directories),
			"FILES" => Some(Self::Files),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ListColumn {
	Title,
	Filename,
	Comment,
	Size,
	Modified,
	Created,
	Accessed,
	Type,
}

impl ListColumn {
	pub fn as_key(self) -> &'static str {
		match self {
			Self::Title => "TITLE",
			Self::Filename => "FILENAME",
			Self::Comment => "COMMENT",
			Self::Size => "SIZE",
			Self::Modified => "MODIFIED",
			Self::Created => "CREATED",
			Self::Accessed => "ACCESSED",
			Self::Type => "TYPE",
		}
	}

	pub fn from_key(value: &str) -> Option<Self> {
		match value.to_ascii_uppercase().as_str() {
			"TITLE" => Some(Self::Title),
			"FILENAME" => Some(Self::Filename),
			"COMMENT" => Some(Self::Comment),
			"SIZE" => Some(Self::Size),
			"MODIFIED" => Some(Self::Modified),
			"CREATED" => Some(Self::Created),
			"ACCESSED" => Some(Self::Accessed),
			"TYPE" => Some(Self::Type),
			_ => None,
		}
	}
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CustomGroup {
	#[serde(alias = "Name")]
	pub name: String,
	#[serde(alias = "Files")]
	pub files: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SortSpec {
	pub key: SortKey,
	pub date_mode: SortDateMode,
	pub alpha_mode: SortAlphaMode,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GroupingSpec {
	pub mode: GroupMode,
	pub groups: Vec<CustomGroup>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ListSpec {
	pub columns: Vec<ListColumn>,
	pub header: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InteractionSpec {
	pub open_on_click: bool,
	pub center_focus: bool,
	pub smooth_scrolling: bool,
}

impl Default for InteractionSpec {
	fn default() -> Self {
		Self {
			open_on_click: true,
			center_focus: true,
			smooth_scrolling: true,
		}
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabelSpec {
	pub show: bool,
	pub beside: bool,
	pub show_filename: bool,
	pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GridSizing {
	FixedLines { lines: u8 },
	FixedIcon { icon_size: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridSpec {
	pub sizing: GridSizing,
	pub lines: u8,
	/// The cells the viewport shows without scrolling: columns and rows. The
	/// cell size is fitted so both counts are whole; a partial slot never
	/// straddles the edge of the pane.
	pub visible: GridExtent,
	pub icon_size: f64,
	pub cell: Size,
	pub gap: f64,
	pub labels: LabelSpec,
	pub horizontal: bool,
}

#[derive(
	Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct GridExtent {
	pub columns: u32,
	pub rows: u32,
}

impl GridExtent {
	pub fn is_empty(self) -> bool {
		self.columns == 0 || self.rows == 0
	}
}

#[derive(
	Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct PaneId(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FocusSpec {
	pub pane: PaneId,
	pub item: Option<ItemId>,
	/// The cell the cursor occupies. Unlike `item` it is also present when
	/// empty slots can take the focus, which is how a frontend draws the
	/// brackets around an empty cell.
	pub cursor: Option<(i32, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SlotId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotSpec {
	pub id: SlotId,
	pub item: ItemId,
	pub cell: (u32, u32),
	pub rect: Rect,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeaderSpec {
	pub title: String,
	pub item: Option<ItemId>,
	pub group: u16,
	pub cell: (u32, u32),
	pub rect: Rect,
	/// A horizontal grid reserves a narrow column for each group heading.
	/// The frontend rotates that label to read along the group.
	pub rotated: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Preview {
	#[default]
	None,
	Image,
	Text,
	Thumbnail,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetadataRow {
	pub label: String,
	pub value: String,
}

#[derive(Clone, Debug)]
pub enum FolderMode {
	Grid(GridSpec),
	List(ListSpec),
}

#[derive(Clone, Debug)]
pub struct FolderView {
	pub revision: u64,
	pub mode: FolderMode,
	pub sort: SortSpec,
	pub grouping: GroupingSpec,
	pub slots: Vec<SlotSpec>,
	pub headers: Vec<HeaderSpec>,
	/// The full cell grid the view navigates, including empty cells. Free
	/// placement extends it past the items so there is always somewhere to
	/// drop, and empty cells are part of the view rather than a gap.
	pub grid_extent: GridExtent,
	pub focus: FocusSpec,
	pub interaction: InteractionSpec,
}

#[derive(Clone, Debug)]
pub struct FileView {
	pub revision: u64,
	pub item: ItemId,
	pub mime: String,
	pub thumbnail: Option<PathBuf>,
	pub metadata: Vec<MetadataRow>,
	pub preview: Preview,
	pub interaction: InteractionSpec,
}

#[derive(Clone, Debug)]
pub enum ViewSpec {
	Folder(FolderView),
	File(FileView),
}

/// Resolves the grid from the folder config and the measurements the frontend
/// supplies.
pub fn grid_spec(config: &Config, request: &ViewRequest) -> GridSpec {
	let small = request.metrics.small_spacing;
	let grid_unit = request.metrics.grid_unit;
	let horizontal = config.scroll_horizontal;
	let beside = config.show_labels && config.labels_beside_icons;
	let gap = if !config.show_labels { 0.0 } else { small };
	let base_label_height = request.metrics.label_height.ceil() + small;

	let bar = if horizontal {
		request.viewport.horizontal_scrollbar
	} else {
		request.viewport.vertical_scrollbar
	};
	// The axis the grid may fill, and the cross axis. A frontend that draws no
	// scrollbar asks for none and gets the whole axis.
	let main_axis = ((if horizontal {
		request.viewport.height
	} else {
		request.viewport.width
	}) - bar)
		.max(1.0);
	let cross_axis = (if horizontal {
		request.viewport.width
	} else {
		request.viewport.height
	})
	.max(1.0);

	let (sizing, lines, cell, icon_size, label_height) = if beside {
		let padding = small * 2.0;
		let main = (main_axis - gap).max(1.0);
		let (sizing, lines, icon_size) = match config.grid_sizing() {
			GridSizing::FixedLines { lines } => {
				let lines = lines as f64;
				let cell = if lines <= 1.0 {
					main_axis
				} else {
					main / lines - gap
				};
				let icon = (cell - padding).clamp(16.0, 256.0);
				(
					GridSizing::FixedLines { lines: lines as u8 },
					lines as u8,
					icon,
				)
			}
			GridSizing::FixedIcon { icon_size } => {
				let icon = icon_size as f64;
				let pitch = icon + padding + gap;
				let lines = (((main + gap) / pitch).floor() as i64).clamp(1, 255) as u8;
				(GridSizing::FixedIcon { icon_size }, lines, icon)
			}
		};
		let cell = Size::new(
			(grid_unit * 10.0).max(icon_size + grid_unit * 7.0 + grid_unit * 2.0),
			(grid_unit * 2.0).max(icon_size + small * 2.0),
		);
		let scroll_cell = if horizontal { cell.width } else { cell.height };
		let scroll_count =
			(((cross_axis + gap) / (scroll_cell + gap)).floor() as i64).clamp(1, 255) as u32;
		let fitted = ((cross_axis + gap) / scroll_count as f64 - gap).max(1.0);
		let cell = if horizontal {
			Size::new(fitted, cell.height)
		} else {
			Size::new(cell.width, fitted)
		};
		(sizing, lines, cell, icon_size, base_label_height)
	} else {
		let (sizing, lines, cell_size, icon_size, label_height) = match config.grid_sizing() {
			GridSizing::FixedLines { lines } => {
				let lines_f = lines as f64;
				let from_main = if lines_f <= 1.0 {
					main_axis
				} else {
					((main_axis - (lines_f - 1.0) * gap) / lines_f).max(16.0)
				};
				let cell_size = if horizontal {
					let cols = ((cross_axis + gap) / (from_main + gap)).ceil().max(1.0);
					((cross_axis - (cols - 1.0) * gap) / cols).min(from_main).max(16.0)
				} else {
					from_main.min(cross_axis).max(16.0)
				};
				let (icon_size, label_height) = if !config.show_labels {
					(cell_size, base_label_height)
				} else if cell_size >= 16.0 + base_label_height {
					((cell_size - base_label_height).clamp(16.0, 256.0), base_label_height)
				} else {
					let icon = (cell_size * 0.55).max(16.0).min(cell_size);
					(icon, (cell_size - icon).max(0.0))
				};
				(
					GridSizing::FixedLines { lines },
					lines,
					cell_size,
					icon_size,
					label_height,
				)
			}
			GridSizing::FixedIcon { icon_size } => {
				let icon = icon_size as f64;
				let cell_size = if config.show_labels {
					icon + base_label_height
				} else {
					icon
				};
				let lines = (((main_axis + gap) / (cell_size + gap)).floor() as i64).clamp(1, 255)
					as u8;
				(
					GridSizing::FixedIcon { icon_size },
					lines,
					cell_size,
					icon,
					base_label_height,
				)
			}
		};
		(
			sizing,
			lines,
			Size::new(cell_size, cell_size),
			icon_size,
			label_height,
		)
	};

	let labels = LabelSpec {
		show: config.show_labels,
		beside,
		show_filename: config.label_text == LabelText::Filename,
		height: label_height,
	};

	let scroll_cell = if horizontal { cell.width } else { cell.height };
	let scroll_count =
		(((cross_axis + gap) / (scroll_cell + gap)).floor() as i64).clamp(1, 255) as u32;
	let visible = if horizontal {
		GridExtent {
			columns: scroll_count,
			rows: u32::from(lines),
		}
	} else {
		GridExtent {
			columns: u32::from(lines),
			rows: scroll_count,
		}
	};

	GridSpec {
		sizing,
		lines,
		visible,
		icon_size,
		cell,
		gap,
		labels,
		horizontal,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::config::{Config, ConfigKey, ConfigValue};

	fn request(width: f64, height: f64) -> ViewRequest {
		ViewRequest {
			viewport: Viewport {
				width,
				height,
				horizontal_scrollbar: 8.0,
				vertical_scrollbar: 8.0,
			},
			metrics: Metrics {
				grid_unit: 18.0,
				small_spacing: 4.0,
				medium_spacing: 6.0,
				large_spacing: 8.0,
				label_height: 16.0,
			},
		}
	}

	fn config(key: ConfigKey, value: ConfigValue) -> Config {
		let mut config = Config::default();
		config.set(key, value).unwrap();
		config
	}

	#[test]
	fn comment_is_a_list_column() {
		assert_eq!(ListColumn::from_key("comment"), Some(ListColumn::Comment));
		assert_eq!(ListColumn::Comment.as_key(), "COMMENT");
	}

	#[test]
	fn fixed_lines_keeps_the_line_count() {
		let config = config(ConfigKey::Lines, ConfigValue::Int(4));
		let spec = grid_spec(&config, &request(400.0, 300.0));
		assert_eq!(spec.lines, 4);
		assert_eq!(spec.sizing, GridSizing::FixedLines { lines: 4 });
		assert!(spec.icon_size >= 16.0 && spec.icon_size <= 256.0);
	}

	#[test]
	fn one_line_sizes_the_icons_to_the_strip() {
		let mut config = Config::default();
		config.set(ConfigKey::Lines, ConfigValue::Int(1)).unwrap();
		config
			.set(
				ConfigKey::ScrollDirection,
				ConfigValue::Str("HORIZONTAL".into()),
			)
			.unwrap();
		config
			.set(ConfigKey::ShowLabels, ConfigValue::Bool(false))
			.unwrap();
		let spec = grid_spec(&config, &request(400.0, 56.0));
		assert_eq!(spec.lines, 1);
		assert!(spec.icon_size >= 32.0);
	}

	#[test]
	fn auto_lines_means_five() {
		let config = config(ConfigKey::Lines, ConfigValue::Int(0));
		let spec = grid_spec(&config, &request(400.0, 300.0));
		assert_eq!(spec.lines, 5);
		assert_eq!(spec.sizing, GridSizing::FixedLines { lines: 5 });
	}

	#[test]
	fn fixed_icon_derives_the_line_count() {
		let mut config = Config::default();
		config
			.set(ConfigKey::GridMode, ConfigValue::Str("SIZE".into()))
			.unwrap();
		config
			.set(ConfigKey::GridSize, ConfigValue::Int(64))
			.unwrap();
		let spec = grid_spec(&config, &request(400.0, 300.0));
		assert_eq!(spec.sizing, GridSizing::FixedIcon { icon_size: 64 });
		assert_eq!(spec.icon_size, 64.0);
		assert!(spec.lines >= 1);
	}

	#[test]
	fn fixed_icon_fills_a_wide_viewport() {
		let mut config = Config::default();
		config
			.set(ConfigKey::GridMode, ConfigValue::Str("SIZE".into()))
			.unwrap();
		config
			.set(ConfigKey::GridSize, ConfigValue::Int(32))
			.unwrap();
		let spec = grid_spec(&config, &request(1280.0, 720.0));
		assert!(spec.lines > 8, "wide views need more than eight columns");
	}

	#[test]
	fn horizontal_labels_below_keep_the_icon_readable() {
		let mut config = Config::default();
		config
			.set(
				ConfigKey::ScrollDirection,
				ConfigValue::Str("HORIZONTAL".into()),
			)
			.unwrap();
		config
			.set(ConfigKey::ShowLabels, ConfigValue::Bool(true))
			.unwrap();
		config.set(ConfigKey::Lines, ConfigValue::Int(2)).unwrap();
		let spec = grid_spec(&config, &request(400.0, 300.0));
		assert!(
			spec.icon_size >= 100.0,
			"the label space is already in the cell; icon {} is too small",
			spec.icon_size
		);
		assert!(
			(spec.cell.height - (spec.icon_size + spec.labels.height)).abs() < 1.0,
			"a labelled horizontal cell is the icon plus one label height"
		);
	}

	#[test]
	fn grid_size_is_clamped() {
		let mut config = Config::default();
		config
			.set(ConfigKey::GridMode, ConfigValue::Str("SIZE".into()))
			.unwrap();
		config
			.set(ConfigKey::GridSize, ConfigValue::Int(4000))
			.unwrap();
		let spec = grid_spec(&config, &request(400.0, 300.0));
		assert_eq!(spec.icon_size, 256.0);

		config
			.set(ConfigKey::GridSize, ConfigValue::Int(0))
			.unwrap();
		let spec = grid_spec(&config, &request(400.0, 300.0));
		assert_eq!(spec.icon_size, 72.0);
	}

	#[test]
	fn a_horizontal_grid_fits_whole_columns_on_the_scrolling_axis() {
		let mut config = Config::default();
		config
			.set(
				ConfigKey::ScrollDirection,
				ConfigValue::Str("HORIZONTAL".into()),
			)
			.unwrap();
		config.set(ConfigKey::Lines, ConfigValue::Int(2)).unwrap();
		let request = request(400.0, 300.0);
		let spec = grid_spec(&config, &request);
		assert_eq!(spec.cell.width, spec.cell.height);
		let spanned = spec.visible.columns as f64 * spec.cell.width
			+ (spec.visible.columns.saturating_sub(1)) as f64 * spec.gap;
		assert!(
			spanned <= request.viewport.width + 0.01,
			"{:?} columns span {spanned}, viewport is {}",
			spec.visible,
			request.viewport.width
		);
		assert_eq!(spec.visible.rows, 2);
	}

	#[test]
	fn a_vertical_grid_fits_whole_rows_on_the_scrolling_axis() {
		let mut config = Config::default();
		config.set(ConfigKey::Lines, ConfigValue::Int(3)).unwrap();
		let request = request(400.0, 300.0);
		let spec = grid_spec(&config, &request);
		assert_eq!(spec.cell.width, spec.cell.height);
		let spanned = spec.visible.rows as f64 * spec.cell.height
			+ (spec.visible.rows.saturating_sub(1)) as f64 * spec.gap;
		assert!(
			spanned <= request.viewport.height + 0.01,
			"{:?} rows span {spanned}, viewport is {}",
			spec.visible,
			request.viewport.height
		);
		assert_eq!(spec.visible.columns, 3);
	}

	#[test]
	fn slots_without_beside_labels_are_square_and_edge_to_edge_without_labels() {
		for horizontal in [false, true] {
			let mut config = Config::default();
			config
				.set(
					ConfigKey::ScrollDirection,
					ConfigValue::Str(if horizontal { "HORIZONTAL" } else { "VERTICAL" }.into()),
				)
				.unwrap();
			config.set(ConfigKey::ShowLabels, ConfigValue::Bool(false)).unwrap();
			config.set(ConfigKey::Lines, ConfigValue::Int(2)).unwrap();
			let spec = grid_spec(&config, &request(500.0, 270.0));
			assert_eq!(spec.cell.width, spec.cell.height);
			assert_eq!(spec.gap, 0.0);
			assert_eq!(spec.icon_size, spec.cell.width);
		}
	}

	#[test]
	fn all_line_modes_fit_within_the_viewport_without_half_off_screen_slots() {
		let mut req = request(500.0, 270.0);
		req.viewport.horizontal_scrollbar = 0.0;
		req.viewport.vertical_scrollbar = 0.0;
		req.metrics.label_height = 30.0;
		for horizontal in [false, true] {
			for show_labels in [false, true] {
				for lines in 1..=6 {
					let mut config = Config::default();
					config
						.set(
							ConfigKey::ScrollDirection,
							ConfigValue::Str(
								if horizontal { "HORIZONTAL" } else { "VERTICAL" }.into(),
							),
						)
						.unwrap();
					config
						.set(ConfigKey::ShowLabels, ConfigValue::Bool(show_labels))
						.unwrap();
					config.set(ConfigKey::Lines, ConfigValue::Int(lines)).unwrap();
					let spec = grid_spec(&config, &req);
					assert_eq!(spec.cell.width, spec.cell.height);
					let used_w = spec.visible.columns as f64 * spec.cell.width
						+ spec.visible.columns.saturating_sub(1) as f64 * spec.gap;
					let used_h = spec.visible.rows as f64 * spec.cell.height
						+ spec.visible.rows.saturating_sub(1) as f64 * spec.gap;
					assert!(
						used_w <= req.viewport.width + 0.01,
						"lines={lines} h={horizontal} labels={show_labels} used_w={used_w} > {}",
						req.viewport.width
					);
					assert!(
						used_h <= req.viewport.height + 0.01,
						"lines={lines} h={horizontal} labels={show_labels} used_h={used_h} > {}",
						req.viewport.height
					);
					if horizontal {
						assert!(
							(used_w - req.viewport.width).abs() < 0.01,
							"lines={lines} labels={show_labels} used_w={used_w} != {}",
							req.viewport.width
						);
					} else {
						assert!(
							(used_w - req.viewport.width).abs() < 0.01 || lines == 1,
							"lines={lines} labels={show_labels} used_w={used_w} != {}",
							req.viewport.width
						);
					}
				}
			}
		}
	}

	#[test]
	fn a_tiny_viewport_keeps_the_line_count_and_a_minimum_cell() {
		let spec = grid_spec(&Config::default(), &request(10.0, 10.0));
		assert_eq!(spec.lines, 4);
		assert_eq!(spec.icon_size, 16.0);
	}
}
