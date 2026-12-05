use std::io::Cursor;

use crate::{
    errors::LibError,
    melter::Melter,
    tokens::{
        ck3_tokens_resolver, eu4_tokens_resolver, eu5_tokens_resolver, imperator_tokens_resolver,
        vic3_tokens_resolver,
    },
    MeltedBuffer,
};
use eu4save::file::{Eu4FileEntryName, Eu4SliceFile, Eu4Zip};
use eu5save::{JominiFileKind, SaveDataKind};
use hoi4save::file::Hoi4SliceFile;
use jomini::envelope::{JominiFile, ReaderAt, SaveMetadataKind, SaveReader};

pub enum PdsFileResult<'a> {
    Ok(PdsFile<'a>),
    Err(LibError),
}

pub enum PdsFile<'a> {
    Eu4(Eu4SliceFile<'a>),
    Ck3(jomini::envelope::JominiFile<Cursor<&'a [u8]>>),
    Imperator(jomini::envelope::JominiFile<Cursor<&'a [u8]>>),
    Hoi4(Hoi4SliceFile<'a>),
    Vic3(jomini::envelope::JominiFile<Cursor<&'a [u8]>>),
    Eu5(jomini::envelope::JominiFile<Cursor<&'a [u8]>>),
}

impl PdsFile<'_> {
    pub(crate) fn meta(&self) -> Option<PdsMeta<'_>> {
        match self {
            PdsFile::Eu4(file) => {
                let eu4save::file::Eu4SliceFileKind::Zip(zip) = file.kind() else {
                    return None;
                };

                Some(PdsMeta::Eu4(zip.clone()))
            }
            PdsFile::Ck3(file) => Some(PdsMeta::Ck3(file.clone())),
            PdsFile::Imperator(file) => Some(PdsMeta::Imperator(file.clone())),
            PdsFile::Hoi4(_) => None,
            PdsFile::Vic3(file) => Some(PdsMeta::Vic3(file.clone())),
            PdsFile::Eu5(file) => Some(PdsMeta::Eu5(file.clone())),
        }
    }

    pub(crate) fn melt_file(&self) -> Result<MeltedBuffer, LibError> {
        match self {
            PdsFile::Eu4(file) => Melter::melt(file),
            PdsFile::Hoi4(file) => Melter::melt(file),

            PdsFile::Ck3(file) => match file.kind() {
                JominiFileKind::Uncompressed(SaveDataKind::Text(_)) => Ok(MeltedBuffer::Verbatim),
                JominiFileKind::Uncompressed(SaveDataKind::Binary(binary)) => {
                    let options = ck3save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(ck3save::FailedResolveStrategy::Stringify);
                    let mut output = Cursor::new(Vec::new());
                    let doc = ck3save::Ck3Melt::melt(
                        &mut &*binary,
                        options,
                        ck3_tokens_resolver(),
                        &mut output,
                    )?;
                    Ok(MeltedBuffer::Binary {
                        body: output.into_inner(),
                        unknown_tokens: !doc.unknown_tokens().is_empty(),
                    })
                }
                JominiFileKind::Zip(zip) => {
                    let options = ck3save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(ck3save::FailedResolveStrategy::Stringify);
                    let mut output = Cursor::new(Vec::new());
                    let doc = ck3save::Ck3Melt::melt(
                        &mut &*zip,
                        options,
                        ck3_tokens_resolver(),
                        &mut output,
                    )?;
                    if file.header().kind().is_text() {
                        Ok(MeltedBuffer::Text {
                            header: Vec::new(),
                            body: output.into_inner(),
                        })
                    } else {
                        Ok(MeltedBuffer::Binary {
                            body: output.into_inner(),
                            unknown_tokens: !doc.unknown_tokens().is_empty(),
                        })
                    }
                }
            },
            PdsFile::Imperator(file) => match file.kind() {
                JominiFileKind::Uncompressed(SaveDataKind::Text(_)) => Ok(MeltedBuffer::Verbatim),
                JominiFileKind::Uncompressed(SaveDataKind::Binary(binary)) => {
                    let options = imperator_save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(imperator_save::FailedResolveStrategy::Stringify);
                    let mut output = Cursor::new(Vec::new());
                    let doc = imperator_save::ImperatorMelt::melt(
                        &mut &*binary,
                        options,
                        imperator_tokens_resolver(),
                        &mut output,
                    )?;
                    Ok(MeltedBuffer::Binary {
                        body: output.into_inner(),
                        unknown_tokens: !doc.unknown_tokens().is_empty(),
                    })
                }
                JominiFileKind::Zip(zip) => {
                    let options = imperator_save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(imperator_save::FailedResolveStrategy::Stringify);
                    let mut output = Cursor::new(Vec::new());
                    let doc = imperator_save::ImperatorMelt::melt(
                        &mut &*zip,
                        options,
                        imperator_tokens_resolver(),
                        &mut output,
                    )?;
                    if file.header().kind().is_text() {
                        Ok(MeltedBuffer::Text {
                            header: Vec::new(),
                            body: output.into_inner(),
                        })
                    } else {
                        Ok(MeltedBuffer::Binary {
                            body: output.into_inner(),
                            unknown_tokens: !doc.unknown_tokens().is_empty(),
                        })
                    }
                }
            },

            PdsFile::Vic3(file) => match file.kind() {
                JominiFileKind::Uncompressed(SaveDataKind::Text(_)) => Ok(MeltedBuffer::Verbatim),
                JominiFileKind::Uncompressed(SaveDataKind::Binary(binary)) => {
                    let options = vic3save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(vic3save::FailedResolveStrategy::Stringify);
                    let mut output = Cursor::new(Vec::new());
                    let doc = vic3save::Vic3Melt::melt(
                        &mut &*binary,
                        options,
                        vic3_tokens_resolver(),
                        &mut output,
                    )?;
                    Ok(MeltedBuffer::Binary {
                        body: output.into_inner(),
                        unknown_tokens: !doc.unknown_tokens().is_empty(),
                    })
                }
                JominiFileKind::Zip(zip) => {
                    let options = vic3save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(vic3save::FailedResolveStrategy::Stringify);
                    let mut output = Cursor::new(Vec::new());
                    let doc = vic3save::Vic3Melt::melt(
                        &mut &*zip,
                        options,
                        vic3_tokens_resolver(),
                        &mut output,
                    )?;
                    if file.header().kind().is_text() {
                        Ok(MeltedBuffer::Text {
                            header: Vec::new(),
                            body: output.into_inner(),
                        })
                    } else {
                        Ok(MeltedBuffer::Binary {
                            body: output.into_inner(),
                            unknown_tokens: !doc.unknown_tokens().is_empty(),
                        })
                    }
                }
            },

            PdsFile::Eu5(file) => match file.kind() {
                JominiFileKind::Uncompressed(SaveDataKind::Text(_)) => Ok(MeltedBuffer::Verbatim),
                JominiFileKind::Uncompressed(SaveDataKind::Binary(_)) => {
                    Err(eu5_uncompressed_binary_unsupported())
                }
                JominiFileKind::Zip(zip) => {
                    let options = eu5save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(eu5save::FailedResolveStrategy::Stringify);
                    let mut output = Cursor::new(Vec::new());
                    let resolver = eu5save::SaveResolver::create(zip, eu5_tokens_resolver())?;
                    let doc = eu5save::Eu5Melt::melt(&mut &*zip, options, resolver, &mut output)?;
                    if file.header().kind().is_text() {
                        Ok(MeltedBuffer::Text {
                            header: Vec::new(),
                            body: output.into_inner(),
                        })
                    } else {
                        Ok(MeltedBuffer::Binary {
                            body: output.into_inner(),
                            unknown_tokens: !doc.unknown_tokens().is_empty(),
                        })
                    }
                }
            },
        }
    }

    pub(crate) fn is_binary(&self) -> bool {
        match self {
            PdsFile::Eu4(file) => file.encoding().is_binary(),
            PdsFile::Ck3(file)
            | PdsFile::Imperator(file)
            | PdsFile::Eu5(file)
            | PdsFile::Vic3(file) => file.header().kind().is_binary(),
            PdsFile::Hoi4(file) => matches!(file.encoding(), hoi4save::Encoding::Binary),
        }
    }
}

pub enum PdsMeta<'data> {
    Eu4(Box<Eu4Zip<Cursor<&'data [u8]>>>),
    Ck3(jomini::envelope::JominiFile<Cursor<&'data [u8]>>),
    Imperator(jomini::envelope::JominiFile<Cursor<&'data [u8]>>),
    Vic3(jomini::envelope::JominiFile<Cursor<&'data [u8]>>),
    Eu5(jomini::envelope::JominiFile<Cursor<&'data [u8]>>),
}

impl PdsMeta<'_> {
    pub(crate) fn melt(&self) -> Result<MeltedBuffer, LibError> {
        match self {
            PdsMeta::Eu4(zip) => {
                let mut meta = zip.get(Eu4FileEntryName::Meta)?;
                let mut body = Vec::new();
                if zip.encoding().is_text() {
                    // Text metadata, header included, is already plaintext
                    std::io::copy(&mut meta, &mut body).map_err(eu4save::Eu4Error::from)?;
                    Ok(MeltedBuffer::Text {
                        header: Vec::new(),
                        body,
                    })
                } else {
                    let options = eu4save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(eu4save::FailedResolveStrategy::Stringify);
                    let doc = meta.melt(options, eu4_tokens_resolver(), &mut body)?;
                    Ok(MeltedBuffer::Binary {
                        body,
                        unknown_tokens: !doc.unknown_tokens().is_empty(),
                    })
                }
            }
            PdsMeta::Ck3(file) => melt_meta(file, |meta, output| {
                let options = ck3save::MeltOptions::new()
                    .verbatim(true)
                    .on_failed_resolve(ck3save::FailedResolveStrategy::Stringify);
                let doc = ck3save::Ck3Melt::melt(meta, options, ck3_tokens_resolver(), output)?;
                Ok(!doc.unknown_tokens().is_empty())
            }),
            PdsMeta::Imperator(file) => melt_meta(file, |meta, output| {
                let options = imperator_save::MeltOptions::new()
                    .verbatim(true)
                    .on_failed_resolve(imperator_save::FailedResolveStrategy::Stringify);
                let doc = imperator_save::ImperatorMelt::melt(
                    meta,
                    options,
                    imperator_tokens_resolver(),
                    output,
                )?;
                Ok(!doc.unknown_tokens().is_empty())
            }),
            PdsMeta::Vic3(file) => melt_meta(file, |meta, output| {
                let options = vic3save::MeltOptions::new()
                    .verbatim(true)
                    .on_failed_resolve(vic3save::FailedResolveStrategy::Stringify);
                let doc = vic3save::Vic3Melt::melt(meta, options, vic3_tokens_resolver(), output)?;
                Ok(!doc.unknown_tokens().is_empty())
            }),
            PdsMeta::Eu5(file) => {
                if matches!(
                    file.kind(),
                    JominiFileKind::Uncompressed(SaveDataKind::Binary(_))
                ) {
                    return Err(eu5_uncompressed_binary_unsupported());
                }

                melt_meta(file, |meta, output| {
                    let options = eu5save::MeltOptions::new()
                        .verbatim(true)
                        .on_failed_resolve(eu5save::FailedResolveStrategy::Stringify);
                    let resolver = eu5save::SaveResolver::from_file(file, eu5_tokens_resolver())?;
                    let doc = eu5save::Eu5Melt::melt(meta, options, resolver, output)?;
                    Ok(!doc.unknown_tokens().is_empty())
                })
            }
        }
    }
}

/// Melts the metadata section of a save, whether it sits between the header
/// and gamestate of an uncompressed save or is stored in the zip.
///
/// `melt` writes the melted metadata to the given buffer and returns whether
/// it encountered unknown tokens.
fn melt_meta<R: ReaderAt>(
    file: &JominiFile<R>,
    melt: impl FnOnce(&mut SaveMetadataKind<SaveReader<&R>>, &mut Vec<u8>) -> Result<bool, LibError>,
) -> Result<MeltedBuffer, LibError> {
    let mut meta = file.meta()?;
    let mut body = Vec::new();
    let unknown_tokens = melt(&mut meta, &mut body)?;

    // The melted output starts with its own save header
    Ok(match meta {
        SaveMetadataKind::Text(_) => MeltedBuffer::Text {
            header: Vec::new(),
            body,
        },
        SaveMetadataKind::Binary(_) => MeltedBuffer::Binary {
            body,
            unknown_tokens,
        },
    })
}

/// Uncompressed binary EU5 saves lack the string lookup table that melting
/// requires.
fn eu5_uncompressed_binary_unsupported() -> LibError {
    LibError::UnsupportedOperation(String::from("melting uncompressed eu5 binary"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Reads a save written by the game, which CI downloads from the
    /// pdx.tools CDN into `assets/saves`.
    fn fixture(game: &str, name: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("saves")
            .join(name);
        std::fs::read(&path).unwrap_or_else(|e| {
            panic!(
                "unable to read {}: {}\ndownload it from https://cdn-dev.pdx.tools/{}-saves/{}",
                path.display(),
                e,
                game,
                name
            )
        })
    }

    fn into_bytes(melt: MeltedBuffer, input: &[u8]) -> Vec<u8> {
        match melt {
            MeltedBuffer::Verbatim => input.to_vec(),
            MeltedBuffer::Text { header, body } => [header, body].concat(),
            MeltedBuffer::Binary { body, .. } => body,
        }
    }

    fn melt_meta_and_save(file: PdsFile, input: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let meta = file.meta().expect("save to have metadata").melt().unwrap();
        let save = file.melt_file().unwrap();
        (into_bytes(meta, input), into_bytes(save, input))
    }

    /// A melted save starts with its melted metadata, so the metadata must be
    /// a strict prefix of the melted save: the header and metadata sections
    /// without any of the gamestate.
    fn assert_strict_prefix(meta: &[u8], save: &[u8]) {
        assert!(
            meta.len() < save.len(),
            "metadata ({} bytes) is not smaller than the save ({} bytes)",
            meta.len(),
            save.len()
        );
        assert!(save.starts_with(meta), "save does not start with metadata");
    }

    fn assert_meta_excludes_gamestate(file: PdsFile, input: &[u8]) {
        let (meta, save) = melt_meta_and_save(file, input);
        assert_strict_prefix(&meta, &save);
    }

    /// Each entry of an EU4 zip ends with its own checksum. A melted binary
    /// save keeps only the last entry's checksum and starts the next entry
    /// right after a closing brace, so the comparison leaves out the trailing
    /// checksum line along with the line break before it.
    fn without_trailing_checksum(meta: &[u8]) -> &[u8] {
        let trimmed = meta.strip_suffix(b"\n").unwrap_or(meta);
        match trimmed.iter().rposition(|&b| b == b'\n') {
            Some(i) if trimmed[i + 1..].starts_with(b"checksum=") => &meta[..i],
            _ => meta,
        }
    }

    #[test]
    fn eu4_binary_zip_meta() {
        let data = fixture("eu4", "kandy2.bin.eu4");
        let file = eu4save::Eu4File::from_slice(data.as_slice()).unwrap();
        assert_eq!(file.encoding(), eu4save::Encoding::BinaryZip);
        let (meta, save) = melt_meta_and_save(PdsFile::Eu4(file), &data);
        assert_strict_prefix(without_trailing_checksum(&meta), &save);
    }

    #[test]
    fn eu4_text_zip_meta() {
        let data = fixture("eu4", "eng.txt.compressed.eu4");
        let file = eu4save::Eu4File::from_slice(data.as_slice()).unwrap();
        assert_eq!(file.encoding(), eu4save::Encoding::TextZip);
        assert_meta_excludes_gamestate(PdsFile::Eu4(file), &data);
    }

    #[test]
    fn ck3_uncompressed_binary_meta() {
        let data = fixture("ck3", "autosave.ck3");
        let file = ck3save::Ck3File::from_slice(data.as_slice()).unwrap();
        assert!(file.header().kind().is_binary());
        assert_meta_excludes_gamestate(PdsFile::Ck3(file), &data);
    }

    #[test]
    fn imperator_uncompressed_text_meta() {
        let data = fixture("imperator", "debug-save.rome");
        let file = imperator_save::ImperatorFile::from_slice(data.as_slice()).unwrap();
        assert!(file.header().kind().is_text());
        assert_meta_excludes_gamestate(PdsFile::Imperator(file), &data);
    }

    #[test]
    fn vic3_uncompressed_text_meta() {
        let data = fixture("vic3", "chile-debug.v3");
        let file = vic3save::Vic3File::from_slice(data.as_slice()).unwrap();
        assert!(file.header().kind().is_text());
        assert_meta_excludes_gamestate(PdsFile::Vic3(file), &data);
    }

    #[test]
    fn eu5_uncompressed_text_meta() {
        let data = fixture("eu5", "debug-1.0.eu5");
        let file = eu5save::Eu5File::from_slice(data.as_slice()).unwrap();
        assert!(file.header().kind().is_text());
        assert_meta_excludes_gamestate(PdsFile::Eu5(file), &data);
    }
}
