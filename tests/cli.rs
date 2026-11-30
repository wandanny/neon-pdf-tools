use lopdf::{dictionary, Document, Object};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "neon-pdf-tools-test-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_pdf(path: &Path, pages: u32) {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let mut kids = Vec::new();
    for _ in 0..pages {
        let page_id = document.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        });
        kids.push(page_id.into());
    }
    document.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => pages,
        }),
    );
    let catalog_id = document.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    document.trailer.set("Root", catalog_id);
    document.save(path).unwrap();
}

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_neon-pdf-tools-cli"))
        .args(args)
        .output()
        .expect("failed to run CLI")
}

fn page_count(path: &Path) -> usize {
    Document::load(path).unwrap().get_pages().len()
}

#[test]
fn split_writes_one_file_per_page() {
    let dir = temp_dir();
    let input = dir.join("sample.pdf");
    make_pdf(&input, 3);

    let output = cli(&["split", input.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    for page in 1..=3 {
        let file = dir.join(format!("sample_page_{page}.pdf"));
        assert!(file.exists());
        assert_eq!(page_count(&file), 1);
    }
}

#[test]
fn extract_writes_selected_pages_into_one_pdf() {
    let dir = temp_dir();
    let input = dir.join("sample.pdf");
    make_pdf(&input, 5);

    let output = cli(&["extract", input.to_str().unwrap(), "--pages", "1-2,5"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let file = dir.join("sample_pages_1-2,5.pdf");
    assert_eq!(page_count(&file), 3);
}

#[test]
fn merge_concatenates_in_argument_order() {
    let dir = temp_dir();
    let first = dir.join("a.pdf");
    let second = dir.join("b.pdf");
    make_pdf(&first, 2);
    make_pdf(&second, 3);

    let output = cli(&["merge", first.to_str().unwrap(), second.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert_eq!(page_count(&dir.join("a_merged.pdf")), 5);
}

#[test]
fn rotate_sets_absolute_angle_on_selected_pages() {
    let dir = temp_dir();
    let input = dir.join("sample.pdf");
    make_pdf(&input, 2);

    let output = cli(&[
        "rotate",
        input.to_str().unwrap(),
        "--pages",
        "2",
        "--angle",
        "90",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let document = Document::load(dir.join("sample_rotated.pdf")).unwrap();
    let pages: Vec<_> = document.get_pages().into_values().collect();
    let second = document.get_dictionary(pages[1]).unwrap();
    assert_eq!(second.get(b"Rotate").unwrap().as_i64().unwrap(), 90);
}

#[test]
fn protect_and_decrypt_round_trip() {
    let dir = temp_dir();
    let input = dir.join("sample.pdf");
    make_pdf(&input, 2);

    let protected = cli(&["protect", input.to_str().unwrap(), "--password", "hunter2"]);
    assert!(
        protected.status.success(),
        "{}",
        String::from_utf8_lossy(&protected.stderr)
    );
    let protected_file = dir.join("sample_protected.pdf");
    assert!(Document::load(&protected_file).unwrap().is_encrypted());

    let split = cli(&[
        "split",
        protected_file.to_str().unwrap(),
        "--password",
        "hunter2",
    ]);
    assert!(
        split.status.success(),
        "{}",
        String::from_utf8_lossy(&split.stderr)
    );

    let decrypted = cli(&[
        "decrypt",
        protected_file.to_str().unwrap(),
        "--password",
        "hunter2",
    ]);
    assert!(
        decrypted.status.success(),
        "{}",
        String::from_utf8_lossy(&decrypted.stderr)
    );
    let plain = dir.join("sample_protected_decrypted.pdf");
    assert!(!Document::load(&plain).unwrap().is_encrypted());
    assert_eq!(page_count(&plain), 2);
}

#[test]
fn compress_keeps_pages() {
    let dir = temp_dir();
    let input = dir.join("sample.pdf");
    make_pdf(&input, 2);

    let output = cli(&["compress", input.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert_eq!(page_count(&dir.join("sample_compressed.pdf")), 2);
}
