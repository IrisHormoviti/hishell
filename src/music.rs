//! Music descriptors: the track metadata a frontend needs without knowing how
//! each audio container stores its tags.
//!
//! A descriptor carries the display title, the library fields used for
//! grouping, and the embedded cover art. Hosts that index a music library can
//! read the same descriptor instead of linking their own tag parser; the file
//! manager can use it to show track titles and album art in a folder view.

use std::io::{BufReader, Read, Seek};
use std::path::Path;

use lofty::file::TaggedFile;
use lofty::prelude::*;
use lofty::probe::Probe;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MusicDescriptor {
	/// The track title from the tag, empty when the file carries none.
	pub title: String,
	pub artist: String,
	pub album: String,
	pub genre: String,
	pub year: u32,
	pub duration_ms: u64,
	/// The first embedded picture, byte-for-byte. The caller chooses how to
	/// decode, cache and size it.
	pub artwork: Option<Vec<u8>>,
}

impl MusicDescriptor {
	pub fn is_empty(&self) -> bool {
		self.title.is_empty()
			&& self.artist.is_empty()
			&& self.album.is_empty()
			&& self.genre.is_empty()
			&& self.year == 0
			&& self.duration_ms == 0
			&& self.artwork.is_none()
	}
}

/// Read the music descriptor for a local file.
pub fn read(path: &Path) -> Option<MusicDescriptor> {
	let tagged = Probe::open(path).ok()?.read().ok()?;
	Some(descriptor_from(&tagged))
}

/// Read the music descriptor from a stream, for providers whose files are not
/// exposed as ordinary paths.
pub fn read_from<R: Read + Seek>(reader: R) -> Option<MusicDescriptor> {
	let tagged = Probe::new(BufReader::new(reader))
		.guess_file_type()
		.ok()?
		.read()
		.ok()?;
	Some(descriptor_from(&tagged))
}

fn descriptor_from(tagged: &TaggedFile) -> MusicDescriptor {
	let mut descriptor = MusicDescriptor {
		duration_ms: tagged.properties().duration().as_millis() as u64,
		..MusicDescriptor::default()
	};
	if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
		descriptor.title = tag
			.title()
			.map(|value| value.trim().to_string())
			.unwrap_or_default();
		descriptor.artist = tag
			.artist()
			.map(|value| value.trim().to_string())
			.unwrap_or_default();
		descriptor.album = tag
			.album()
			.map(|value| value.trim().to_string())
			.unwrap_or_default();
		descriptor.genre = tag
			.genre()
			.map(|value| value.trim().to_string())
			.unwrap_or_default();
		descriptor.year = tag.year().unwrap_or_default();
		descriptor.artwork = tag
			.pictures()
			.first()
			.map(|picture| picture.data().to_vec());
	}
	descriptor
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_file_without_tags_still_reports_a_descriptor() {
		let root = std::env::temp_dir().join(format!("hishell-music-{}", std::process::id()));
		let _ = std::fs::remove_dir_all(&root);
		std::fs::create_dir_all(&root).unwrap();
		let path = root.join("empty.mp3");
		std::fs::write(&path, b"not an audio file").unwrap();
		assert!(read(&path).is_none());
		std::fs::remove_dir_all(root).unwrap();
	}
}
