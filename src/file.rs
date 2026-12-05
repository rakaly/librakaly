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
use eu4save::file::{Eu4SliceFile, Eu4Zip};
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
            PdsMeta::Eu4(entry) => {
                let options = eu4save::MeltOptions::new()
                    .verbatim(true)
                    .on_failed_resolve(eu4save::FailedResolveStrategy::Stringify);
                let resolver = eu4_tokens_resolver();
                let mut output = Cursor::new(Vec::new());
                let doc = entry.melt(options, resolver, &mut output)?;
                if entry.encoding().is_text() {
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

    const META_VALUE: i32 = 11111;
    const GAMESTATE_VALUE: i32 = 22222;

    const EQUALS: u16 = 0x0001;
    const OPEN: u16 = 0x0003;
    const CLOSE: u16 = 0x0004;
    const I32: u16 = 0x000c;

    /// Assembles an uncompressed save of the given header kind
    fn uncompressed_save(kind: &str, meta: &[u8], gamestate: &[u8]) -> Vec<u8> {
        let mut data = format!("SAV01{kind}00000000{:08x}\n", meta.len()).into_bytes();
        data.extend_from_slice(meta);
        data.extend_from_slice(gamestate);
        data
    }

    fn binary_tokens(tokens: &[u16]) -> Vec<u8> {
        tokens.iter().flat_map(|x| x.to_le_bytes()).collect()
    }

    /// Binary `key=value`, where key is a token unlikely to resolve
    fn binary_field(key: u16, value: i32) -> Vec<u8> {
        let mut data = binary_tokens(&[key, EQUALS, I32]);
        data.extend_from_slice(&value.to_le_bytes());
        data
    }

    fn text_save() -> Vec<u8> {
        uncompressed_save(
            "00",
            format!("metadata={{ value={META_VALUE} }}\n").as_bytes(),
            format!("gamestate_field={GAMESTATE_VALUE}\n").as_bytes(),
        )
    }

    /// Binary metadata takes the shape `metadata = { version = 6 value = x }`
    /// as CK3 detects its binary format from the version.
    fn binary_save() -> Vec<u8> {
        let meta = [
            binary_tokens(&[0x7ff0, EQUALS, OPEN]),
            binary_field(0x7ff1, 6),
            binary_field(0x7ff2, META_VALUE),
            binary_tokens(&[CLOSE]),
        ]
        .concat();
        uncompressed_save("01", &meta, &binary_field(0x7ff3, GAMESTATE_VALUE))
    }

    fn melted_meta(meta: PdsMeta) -> String {
        let body = match meta.melt().unwrap() {
            MeltedBuffer::Text { header, body } => [header, body].concat(),
            MeltedBuffer::Binary { body, .. } => body,
            MeltedBuffer::Verbatim => panic!("expected melted metadata, got verbatim"),
        };
        String::from_utf8(body).unwrap()
    }

    fn assert_only_meta(melted: &str) {
        assert!(melted.starts_with("SAV"), "missing header: {}", melted);
        assert!(
            melted.contains(&META_VALUE.to_string()),
            "missing metadata: {}",
            melted
        );
        assert!(
            !melted.contains(&GAMESTATE_VALUE.to_string()),
            "includes gamestate: {}",
            melted
        );
    }

    #[test]
    fn uncompressed_text_meta_excludes_gamestate() {
        let data = text_save();
        let file = || JominiFile::from_slice(data.as_slice()).unwrap();
        assert_only_meta(&melted_meta(PdsMeta::Ck3(file())));
        assert_only_meta(&melted_meta(PdsMeta::Imperator(file())));
        assert_only_meta(&melted_meta(PdsMeta::Vic3(file())));
        assert_only_meta(&melted_meta(PdsMeta::Eu5(file())));
    }

    #[test]
    fn uncompressed_binary_meta_excludes_gamestate() {
        let data = binary_save();
        let file = || JominiFile::from_slice(data.as_slice()).unwrap();
        assert_only_meta(&melted_meta(PdsMeta::Ck3(file())));
        assert_only_meta(&melted_meta(PdsMeta::Imperator(file())));
        assert_only_meta(&melted_meta(PdsMeta::Vic3(file())));
    }

    #[test]
    fn uncompressed_binary_eu5_meta_is_unsupported() {
        let data = binary_save();
        let file = JominiFile::from_slice(data.as_slice()).unwrap();
        assert!(matches!(
            PdsMeta::Eu5(file).melt(),
            Err(LibError::UnsupportedOperation(_))
        ));
    }
}
