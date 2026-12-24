use super::*;

fn folder(tag: &str, files: &[&str]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ruztpi-dialog-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("sub")).unwrap();
    for name in files {
        fs::write(root.join(name), b"x").unwrap();
    }
    fs::canonicalize(root).unwrap()
}

fn names(d: &FileDialog) -> Vec<&str> {
    d.entries.iter().map(|e| e.name.as_str()).collect()
}

fn type_text(d: &mut FileDialog, text: &str) {
    for c in text.chars() {
        d.key(u32::from(c), false);
    }
}

const ENTER: u32 = 0xff0d;
const DOWN: u32 = 0xff54;

#[test]
fn filters_and_toggles_hidden_files() {
    let root = folder("filter", &["b.png", "A.JPG", "notes.txt", ".hidden.png"]);
    let mut d = FileDialog::open(&root).extensions(&["png", "jpg"]);
    assert_eq!(names(&d), ["sub", "A.JPG", "b.png"]);
    d.key(u32::from('h'), true);
    assert_eq!(names(&d), ["sub", ".hidden.png", "A.JPG", "b.png"]);
    assert!(d.hidden_shown());
    assert_eq!(names(&FileDialog::open(&root)), ["sub", "A.JPG", "b.png", "notes.txt"]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn opens_by_keyboard_and_double_click() {
    let root = folder("open", &["a.pdf", "b.pdf"]);
    let mut d = FileDialog::open(&root);
    type_text(&mut d, "b");
    assert_eq!(d.key(ENTER, false), Outcome::Accept(root.join("b.pdf")));
    assert_eq!(d.press(LIST.x + 30, LIST.y + 2 + ROW, true), Outcome::Accept(root.join("a.pdf")));
    let mut d = FileDialog::open(&root);
    type_text(&mut d, "nope");
    assert_eq!(d.key(ENTER, false), Outcome::Stay);
    assert!(d.error.is_some());
    // Into the folder and back, which selects it again.
    let mut d = FileDialog::open(&root);
    d.key(DOWN, false);
    d.key(0xff09, false);
    assert_eq!(d.dir, root.join("sub"));
    d.key(0xff08, false);
    assert_eq!((d.dir.as_path(), d.selected), (root.as_path(), Some(0)));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn saves_with_extension_and_asks_before_replacing() {
    let root = folder("save", &["old.txt"]);
    let mut d = FileDialog::save(&root, "new").extensions(&["txt"]);
    assert_eq!(d.key(ENTER, false), Outcome::Accept(root.join("new.txt")));

    let mut d = FileDialog::save(&root, "suggested.txt").extensions(&["txt"]);
    type_text(&mut d, "old");
    assert_eq!(d.key(ENTER, false), Outcome::Stay, "asks first");
    assert_eq!(d.key(0xff1b, false), Outcome::Stay, "Escape closes only the question");
    assert_eq!(d.key(ENTER, false), Outcome::Stay);
    assert_eq!(d.press(YES.x + 5, YES.y + 5, false), Outcome::Stay);
    assert_eq!(d.release(YES.x + 5, YES.y + 5), Outcome::Accept(root.join("old.txt")));

    let current = root.join("old.txt");
    let mut d = FileDialog::save(&root, "old.txt").current(Some(&current));
    assert_eq!(d.key(ENTER, false), Outcome::Accept(current));

    let mut d = FileDialog::save(&root, "missing/x.txt");
    assert_eq!(d.key(ENTER, false), Outcome::Stay);
    assert!(d.error.is_some());

    // A folder selected in the list is entered; the suggested name stays.
    let mut d = FileDialog::save(&root, "x.txt");
    d.key(DOWN, false);
    assert_eq!(d.key(ENTER, false), Outcome::Stay);
    assert_eq!(d.key(ENTER, false), Outcome::Accept(root.join("sub/x.txt")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn renders_every_state() {
    let many: Vec<String> = (0..40).map(|i| format!("berkas-dengan-nama-yang-sangat-panjang-sekali-{i:02}.txt")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let root = folder("render", &many);
    let mut d = FileDialog::save(&root, many[0]);
    assert_eq!(d.render().len(), (WIDTH * HEIGHT) as usize);
    d.wheel(true);
    d.key(ENTER, false);
    assert!(d.replace.is_some());
    d.render();
    fs::remove_dir_all(root).unwrap();
}
