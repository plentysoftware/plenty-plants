//! Photos (handover §9.1): files in 0.20.4's `files/photos`, beside the store's folder, named as 0.20.4 named them
//! (a random `<uuid>.jpg`, or `<hash>.jpg` for one that came from another device before its file), at most 1,600
//! pixels on the long side, upright. A photo from the server or a file is refused over 30 MB. Their hashes for
//! Plenty Connect and other devices are SHA-256 in base64url (Plenty Connect's file names).

use std::fs;
use std::path::PathBuf;

use plants::sync::{hash_of, safe_photo_name, waiting_name, MAX_PHOTO_BYTES};

use crate::keep::{Kept, Problem};
use crate::phone::Ids;

/// The longest side a photo is kept at.
pub const MAX_SIDE: u32 = 1600;

impl Kept {
    /// The photos' folder (`files/photos`).
    pub fn photos_dir(&self) -> PathBuf {
        self.dir()
            .parent()
            .map(|p| p.join("photos"))
            .unwrap_or_else(|| self.dir().join("photos"))
    }

    /// A photo's file, if it's here.
    pub fn photo_path(&self, name: &str) -> Option<PathBuf> {
        if !safe_photo_name(name) {
            return None;
        }
        let p = self.photos_dir().join(name);
        p.is_file().then_some(p)
    }

    /// A photo's bytes.
    pub fn photo_bytes(&self, name: &str) -> Option<Vec<u8>> {
        self.photo_path(name).and_then(|p| fs::read(p).ok())
    }

    /// Keeps a new photo (a camera's or a picked one): upright, at most 1,600 pixels, JPEG; its new name.
    pub fn save_photo(&mut self, bytes: &[u8], ids: &Ids) -> Result<String, Problem> {
        if bytes.len() as u64 > MAX_PHOTO_BYTES {
            return Err(Problem("That photo is too big (over 30 MB).".into()));
        }
        let p = plenty_ui::picture::decode(
            bytes,
            &plenty_ui::picture::Read {
                max_side: MAX_SIDE,
                upright: true,
            },
        )
        .map_err(|_| Problem("That photo couldn't be read.".into()))?;
        let jpeg = p
            .to_jpeg(88)
            .map_err(|_| Problem("That photo couldn't be read.".into()))?;
        let name = format!("{}.jpg", ids.next());
        self.write_photo(&name, &jpeg)?;
        Ok(name)
    }

    fn write_photo(&mut self, name: &str, bytes: &[u8]) -> Result<(), Problem> {
        let dir = self.photos_dir();
        fs::create_dir_all(&dir)?;
        let tmp = dir.join(format!("{name}.part"));
        fs::write(&tmp, bytes)?;
        fs::rename(&tmp, dir.join(name))?;
        let h = hash_of(bytes);
        self.state.device_hashes.insert(name.to_string(), h);
        Ok(())
    }

    /// A photo's hash (from the kept list, or worked out and kept).
    pub fn photo_hash(&mut self, name: &str) -> Option<String> {
        if let Some(h) = self.state.device_hashes.get(name) {
            return Some(h.clone());
        }
        let bytes = self.photo_bytes(name)?;
        let h = hash_of(&bytes);
        self.state.device_hashes.insert(name.to_string(), h.clone());
        Some(h)
    }

    /// The name of the photo here with this hash, if there is one.
    pub fn photo_named(&mut self, hash: &str) -> Option<String> {
        let found = self
            .state
            .device_hashes
            .iter()
            .chain(self.state.server_hashes.iter())
            .find(|(_, h)| h.as_str() == hash)
            .map(|(n, _)| n.clone())
            .filter(|n| self.photo_path(n).is_some());
        found.or_else(|| {
            let w = waiting_name(hash);
            self.photo_path(&w).map(|_| w)
        })
    }

    /// Keeps a photo that came from Plenty Connect or another device, checked against its hash. Its name here
    /// (`<hash>.jpg`, so plants that already name it as waiting find it).
    pub fn keep_photo(&mut self, hash: &str, bytes: &[u8]) -> Option<String> {
        if bytes.len() as u64 > MAX_PHOTO_BYTES || hash_of(bytes) != hash {
            return None;
        }
        if let Some(n) = self.photo_named(hash) {
            return Some(n);
        }
        let name = waiting_name(hash);
        self.write_photo(&name, bytes).ok()?;
        Some(name)
    }

    /// A small copy of a photo for a list (JPEG bytes as kept: the screens shrink them).
    pub fn thumb(&self, name: &str) -> Option<Vec<u8>> {
        self.photo_bytes(name)
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::Fake;
    use crate::keep::Kept;
    use crate::phone::{Ids, Phone};

    fn jpeg() -> Vec<u8> {
        let p = plenty_ui::picture::Picture::from_argb(4, 3, vec![0xFF33_6633; 12]).unwrap();
        p.to_jpeg(90).unwrap()
    }

    #[test]
    fn photos_are_kept_by_name_and_hash() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let name = k.save_photo(&jpeg(), &Ids::new(&f)).unwrap();
        assert!(name.ends_with(".jpg"));
        assert!(f.photos_dir().unwrap().join(&name).is_file());
        let h = k.photo_hash(&name).unwrap();
        assert_eq!(k.photo_named(&h).as_deref(), Some(name.as_str()));
        // from elsewhere: checked against its hash
        let other = b"not a photo but bytes".to_vec();
        assert!(k.keep_photo("x", &other).is_none());
        let oh = plants::sync::hash_of(&other);
        assert_eq!(k.keep_photo(&oh, &other), Some(format!("{oh}.jpg")));
        assert!(k.photo_path("../x").is_none());
    }
}
