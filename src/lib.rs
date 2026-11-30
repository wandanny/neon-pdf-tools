pub mod ranges;

use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::{
    Dictionary, Document, EncryptionState, EncryptionVersion, LoadOptions, Object, Permissions,
};
use rand::RngExt as _;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct PdfInfo {
    pub pages: usize,
    pub encrypted: bool,
    pub rotations: Vec<i64>,
}

pub fn file_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("document")
        .to_owned()
}

pub fn output_path(input: &Path, suffix: &str) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{}_{suffix}.pdf", file_stem(input)))
}

pub fn inspect_pdf(path: &Path, password: Option<&str>) -> Result<PdfInfo, String> {
    let document = load(path, password)?;
    let rotations = document
        .get_pages()
        .into_values()
        .map(|id| {
            document
                .get_dictionary(id)
                .and_then(|dict| dict.get(b"Rotate"))
                .and_then(Object::as_i64)
                .unwrap_or(0)
        })
        .collect();
    Ok(PdfInfo {
        pages: document.get_pages().len(),
        encrypted: document.is_encrypted(),
        rotations,
    })
}

fn load(path: &Path, password: Option<&str>) -> Result<Document, String> {
    let document = match password {
        Some(password) => Document::load_with_options(path, LoadOptions::with_password(password)),
        None => Document::load(path),
    }
    .map_err(|error| format!("Could not open PDF: {error}"))?;
    Ok(document)
}

fn save(document: &mut Document, output: &Path) -> Result<PathBuf, String> {
    document
        .save(output)
        .map_err(|error| format!("Could not write {}: {error}", output.display()))?;
    Ok(output.to_path_buf())
}

pub fn split(
    input: &Path,
    password: Option<&str>,
    mut on_progress: impl FnMut(usize, usize),
) -> Result<Vec<PathBuf>, String> {
    let source = load(input, password)?;
    let page_count = source.get_pages().len() as u32;
    if page_count == 0 {
        return Err("PDF contains no pages".to_owned());
    }

    let mut outputs = Vec::new();
    for page in 1..=page_count {
        on_progress(page as usize, page_count as usize);
        let mut document = source.clone();
        let others: Vec<u32> = (1..=page_count).filter(|number| *number != page).collect();
        document.delete_pages(&others);
        document.prune_objects();
        document.renumber_objects();
        outputs.push(save(
            &mut document,
            &output_path(input, &format!("page_{page}")),
        )?);
    }
    Ok(outputs)
}

pub fn extract(
    input: &Path,
    pages: &[u32],
    password: Option<&str>,
) -> Result<PathBuf, String> {
    let mut document = load(input, password)?;
    let page_count = document.get_pages().len() as u32;
    if pages.is_empty() {
        return Err("No pages selected".to_owned());
    }
    if pages.iter().any(|page| *page == 0 || *page > page_count) {
        return Err(format!("Page selection must be within 1-{page_count}"));
    }

    let remove: Vec<u32> = (1..=page_count)
        .filter(|number| !pages.contains(number))
        .collect();
    document.delete_pages(&remove);
    document.prune_objects();
    document.renumber_objects();
    save(
        &mut document,
        &output_path(input, &format!("pages_{}", ranges::compress_label(pages))),
    )
}

pub fn rotate(
    input: &Path,
    pages: &[u32],
    angle: i64,
    password: Option<&str>,
) -> Result<PathBuf, String> {
    if !matches!(angle, 0 | 90 | 180 | 270) {
        return Err("Rotation must be 0, 90, 180 or 270 degrees".to_owned());
    }
    let mut document = load(input, password)?;
    let all_pages = document.get_pages();
    if pages.is_empty() {
        return Err("No pages selected".to_owned());
    }
    if pages.iter().any(|page| !all_pages.contains_key(page)) {
        return Err("Page selection is outside this document".to_owned());
    }
    for page in pages {
        let id = all_pages[page];
        document
            .get_dictionary_mut(id)
            .map_err(|error| error.to_string())?
            .set("Rotate", angle);
    }
    save(&mut document, &output_path(input, "rotated"))
}

pub fn compress(input: &Path, password: Option<&str>) -> Result<(PathBuf, u64, u64), String> {
    let mut document = load(input, password)?;
    let before = std::fs::metadata(input)
        .map(|metadata| metadata.len())
        .map_err(|error| error.to_string())?;
    document.compress();
    document.prune_objects();
    document.renumber_objects();

    let output = output_path(input, "compressed");
    let mut file = std::fs::File::create(&output)
        .map_err(|error| format!("Could not create {}: {error}", output.display()))?;
    document
        .save_modern(&mut file)
        .map_err(|error| format!("Could not write {}: {error}", output.display()))?;
    drop(file);
    let after = std::fs::metadata(&output)
        .map(|metadata| metadata.len())
        .map_err(|error| error.to_string())?;
    Ok((output, before, after))
}

pub fn protect(input: &Path, password: &str) -> Result<PathBuf, String> {
    if password.is_empty() {
        return Err("Password cannot be empty".to_owned());
    }
    let mut document = load(input, None)?;
    if document.is_encrypted() {
        return Err("Open the source with a password before protecting it again".to_owned());
    }

    let permissions = Permissions::PRINTABLE
        | Permissions::COPYABLE
        | Permissions::COPYABLE_FOR_ACCESSIBILITY
        | Permissions::PRINTABLE_IN_HIGH_QUALITY;
    let mut key = [0u8; 32];
    rand::rng().fill(&mut key);
    let filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let version = EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), filter)]),
        file_encryption_key: &key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: password,
        user_password: password,
        permissions,
    };
    let state = EncryptionState::try_from(version)
        .map_err(|error| format!("Could not prepare encryption: {error}"))?;
    document
        .encrypt(&state)
        .map_err(|error| format!("Could not encrypt: {error}"))?;
    save(&mut document, &output_path(input, "protected"))
}

pub fn decrypt(input: &Path, password: &str) -> Result<PathBuf, String> {
    let mut document = load(input, Some(password))?;
    if document.is_encrypted() {
        return Err("Password did not unlock this PDF".to_owned());
    }
    save(&mut document, &output_path(input, "decrypted"))
}

pub fn merge(inputs: &[PathBuf]) -> Result<PathBuf, String> {
    if inputs.len() < 2 {
        return Err("Choose at least two PDFs to merge".to_owned());
    }
    let mut documents = Vec::new();
    for path in inputs {
        documents.push(load(path, None)?);
    }
    let document = merge_documents(documents)?;
    let first = &inputs[0];
    let output = output_path(first, "merged");
    let mut document = document;
    save(&mut document, &output)
}

fn merge_documents(documents: Vec<Document>) -> Result<Document, String> {
    let mut next_id = 1;
    let mut collected_pages: Vec<(lopdf::ObjectId, Object)> = Vec::new();
    let mut collected_objects: BTreeMap<lopdf::ObjectId, Object> = BTreeMap::new();

    for mut document in documents {
        let page_ids: Vec<lopdf::ObjectId> = document.get_pages().into_values().collect();
        for id in &page_ids {
            let page = materialize_page_attributes(&document, *id)?;
            document.objects.insert(*id, Object::Dictionary(page));
        }
        document.renumber_objects_with(next_id);
        next_id = document.max_id + 1;

        let page_ids: Vec<lopdf::ObjectId> = document.get_pages().into_values().collect();
        for id in page_ids {
            collected_pages.push((
                id,
                document
                    .get_object(id)
                    .map_err(|error| error.to_string())?
                    .clone(),
            ));
        }
        collected_objects.extend(document.objects);
    }

    let mut result = Document::with_version("1.5");
    let mut catalog: Option<(lopdf::ObjectId, Object)> = None;
    let mut pages: Option<(lopdf::ObjectId, Dictionary)> = None;

    for (id, object) in collected_objects {
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                if catalog.is_none() {
                    catalog = Some((id, object));
                }
            }
            b"Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    pages = Some((id, dictionary.clone()));
                }
            }
            b"Page" | b"Outlines" | b"Outline" => {}
            _ => {
                result.objects.insert(id, object);
            }
        }
    }

    let (pages_id, mut pages_dictionary) =
        pages.ok_or_else(|| "No page tree found in source PDFs".to_owned())?;
    pages_dictionary.remove(b"Parent");
    for key in ["MediaBox", "CropBox", "Resources", "Rotate"] {
        pages_dictionary.remove(key.as_bytes());
    }
    pages_dictionary.set("Count", collected_pages.len() as u32);
    pages_dictionary.set(
        "Kids",
        collected_pages
            .iter()
            .map(|(id, _)| Object::Reference(*id))
            .collect::<Vec<_>>(),
    );
    result
        .objects
        .insert(pages_id, Object::Dictionary(pages_dictionary));

    for (id, object) in &collected_pages {
        let mut dictionary = object
            .as_dict()
            .map_err(|error| error.to_string())?
            .clone();
        dictionary.set("Parent", pages_id);
        result.objects.insert(*id, Object::Dictionary(dictionary));
    }

    let (catalog_id, catalog_object) =
        catalog.ok_or_else(|| "No catalog found in source PDFs".to_owned())?;
    let mut catalog_dictionary = catalog_object
        .as_dict()
        .map_err(|error| error.to_string())?
        .clone();
    catalog_dictionary.set("Pages", pages_id);
    catalog_dictionary.remove(b"Outlines");
    result
        .objects
        .insert(catalog_id, Object::Dictionary(catalog_dictionary));
    result.trailer.set("Root", catalog_id);
    result.max_id = result.objects.len() as u32;
    result.renumber_objects();
    Ok(result)
}

fn materialize_page_attributes(
    document: &Document,
    page_id: lopdf::ObjectId,
) -> Result<Dictionary, String> {
    let mut page = document
        .get_dictionary(page_id)
        .map_err(|error| error.to_string())?
        .clone();
    let media_box = inherited_attribute(document, page_id, b"MediaBox")?
        .ok_or_else(|| "Page has no MediaBox".to_owned())?;
    let crop_box = inherited_attribute(document, page_id, b"CropBox")?
        .unwrap_or_else(|| media_box.clone());
    let resources = inherited_attribute(document, page_id, b"Resources")?
        .unwrap_or_else(|| Object::Dictionary(Dictionary::new()));
    let rotation = inherited_attribute(document, page_id, b"Rotate")?
        .unwrap_or(Object::Integer(0));
    page.set("MediaBox", media_box);
    page.set("CropBox", crop_box);
    page.set("Resources", resources);
    page.set("Rotate", rotation);
    Ok(page)
}

fn inherited_attribute(
    document: &Document,
    page_id: lopdf::ObjectId,
    key: &[u8],
) -> Result<Option<Object>, String> {
    let mut current = page_id;
    let mut visited = HashSet::new();
    loop {
        if !visited.insert(current) {
            return Err("Page tree contains a reference cycle".to_owned());
        }
        let node = document
            .get_dictionary(current)
            .map_err(|error| error.to_string())?;
        if let Ok(value) = node.get(key) {
            match document.dereference(value) {
                Ok((_, Object::Null)) | Err(lopdf::Error::ObjectNotFound(_)) => {}
                Ok(_) => return Ok(Some(value.clone())),
                Err(error) => return Err(error.to_string()),
            }
        }
        match node.get(b"Parent") {
            Err(_) | Ok(Object::Null) => return Ok(None),
            Ok(parent) => {
                current = parent
                    .as_reference()
                    .map_err(|error| error.to_string())?;
            }
        }
    }
}
