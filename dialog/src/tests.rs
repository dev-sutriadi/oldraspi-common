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

#[test]
fn takes_several_files() {
    let root = folder("many", &["a.mp3", "b.mp3", "c.mp3", "d.mp3"]);
    let row = |i: i32| (LIST.x + 30, LIST.y + 2 + i * ROW + 2);
    let paths = |names: &[&str]| names.iter().map(|n| root.join(n)).collect::<Vec<_>>();
    let mut d = FileDialog::open(&root).multiple();
    d.press(row(1).0, row(1).1, false);
    d.press_with(row(3).0, row(3).1, false, true, false);
    assert_eq!(d.key(ENTER, false), Outcome::Accept(root.join("a.mp3")));
    assert_eq!(d.chosen(), paths(&["a.mp3", "c.mp3"]));
    d.press_with(row(4).0, row(4).1, false, false, true);
    d.key(ENTER, false);
    assert_eq!(d.chosen(), paths(&["c.mp3", "d.mp3"]));
    d.key(u32::from('a'), true);
    d.render();
    d.key(ENTER, false);
    assert_eq!(d.chosen().len(), 4, "folders are not taken");
    // Typing replaces the selection.
    type_text(&mut d, "b");
    assert_eq!(d.key(ENTER, false), Outcome::Accept(root.join("b.mp3")));
    assert_eq!(d.chosen(), paths(&["b.mp3"]));
    // Without multiple(), Ctrl+click is a plain click.
    let mut d = FileDialog::open(&root);
    d.press_with(row(1).0, row(1).1, false, true, false);
    d.press_with(row(2).0, row(2).1, false, true, false);
    d.key(ENTER, false);
    assert_eq!(d.chosen(), paths(&["b.mp3"]));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn picks_a_folder() {
    let root = folder("pick", &["a.mp3"]);
    let click_ok = |d: &mut FileDialog| {
        d.press(OK.x + 5, OK.y + 5, false);
        d.release(OK.x + 5, OK.y + 5)
    };
    let mut d = FileDialog::folder(&root);
    assert_eq!(names(&d), ["sub"]);
    assert_eq!(click_ok(&mut d), Outcome::Accept(root.clone()));
    d.key(DOWN, false);
    assert_eq!(click_ok(&mut d), Outcome::Accept(root.join("sub")));
    // Enter goes into the folder; Enter again, with nothing selected, takes it.
    assert_eq!(d.key(ENTER, false), Outcome::Stay);
    assert_eq!(d.key(ENTER, false), Outcome::Accept(root.join("sub")));
    d.render();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn edits_the_name_at_the_cursor() {
    let root = folder("edit", &["a.txt"]);
    let (left, right, home, end, delete, backspace) = (0xff51, 0xff53, 0xff50, 0xff57, 0xffff, 0xff08);
    let mut d = FileDialog::save(&root, "gambar.txt").extensions(&["txt"]);
    d.key(home, false);
    type_text(&mut d, "my-");
    assert_eq!(d.name.text(), "my-gambar.txt");
    d.key(end, false);
    for _ in 0..4 {
        d.key(left, false);
    }
    type_text(&mut d, "2");
    d.key(left, false);
    d.key(left, false);
    d.key(delete, false);
    d.key(backspace, false);
    d.key(right, false);
    type_text(&mut d, "é");
    assert_eq!(d.name.text(), "my-gamb2é.txt");
    d.render();
    // A click places the cursor: left of the first letter, then past the last.
    d.press(NAME.x + 2, NAME.y + 8, false);
    type_text(&mut d, "x");
    d.press(NAME.x + NAME.w - 2, NAME.y + 8, false);
    type_text(&mut d, "z");
    assert_eq!(d.name.text(), "xmy-gamb2é.txtz");
    // A click keeps the suggestion instead of letting typing replace it.
    let mut d = FileDialog::save(&root, "surat");
    d.press(NAME.x + NAME.w - 2, NAME.y + 8, false);
    type_text(&mut d, "2");
    assert_eq!(d.name.text(), "surat2");
    // A name longer than the box scrolls with the cursor.
    let mut d = FileDialog::save(&root, &"panjang".repeat(12));
    d.render();
    d.key(home, false);
    d.render();
    type_text(&mut d, "a");
    assert!(d.name.text().starts_with("apanjang"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn edits_words_selections_and_the_clipboard() {
    let root = folder("words", &["a.txt"]);
    let (left, right, home, end, delete, backspace) = (0xff51, 0xff53, 0xff50, 0xff57, 0xffff, 0xff08);
    let ctrl = |d: &mut FileDialog, c: char| {
        d.key(u32::from(c), true);
    };
    // Typing over a suggestion keeps its extension; undo brings it back.
    let mut d = FileDialog::save(&root, "gambar.png");
    type_text(&mut d, "foto baru");
    assert_eq!(d.name.text(), "foto baru.png");
    ctrl(&mut d, 'z');
    assert_eq!(d.name.text(), "gambar.png");
    ctrl(&mut d, 'y');
    assert_eq!(d.name.text(), "foto baru.png");
    // Whole words, both ways.
    d.key(end, false);
    d.key(backspace, true);
    assert_eq!(d.name.text(), "foto baru.");
    d.key(home, false);
    d.key(delete, true);
    assert_eq!(d.name.text(), " baru.");
    d.key(end, false);
    d.key(left, true);
    type_text(&mut d, "x-");
    assert_eq!(d.name.text(), " x-baru.");
    d.key(home, false);
    d.key(right, true);
    d.key(delete, false);
    assert_eq!(d.name.text(), " xbaru.");
    // Select, copy, cut and paste.
    ctrl(&mut d, 'a');
    ctrl(&mut d, 'c');
    d.key(end, false);
    ctrl(&mut d, 'v');
    assert_eq!(d.name.text(), " xbaru. xbaru.");
    d.key_with(home, false, true);
    ctrl(&mut d, 'x');
    assert_eq!(d.name.text(), "");
    ctrl(&mut d, 'v');
    d.key_with(left, false, true);
    d.key_with(left, true, true);
    assert_eq!(d.name.selected(), "xbaru.");
    d.key(backspace, false);
    assert_eq!(d.name.text(), " xbaru. ");
    // Dragging selects and a double click takes a word.
    d.press(NAME.x + 1, NAME.y + 8, false);
    d.motion(NAME.x + NAME.w - 2, NAME.y + 8);
    d.release(NAME.x + NAME.w - 2, NAME.y + 8);
    assert_eq!(d.name.selected(), " xbaru. ");
    d.press(NAME.x + 16, NAME.y + 8, true);
    assert_eq!(d.name.selected(), "xbaru");
    d.render();
    // With several files allowed, Ctrl+A still marks the files.
    let mut d = FileDialog::open(&root).multiple();
    ctrl(&mut d, 'a');
    assert_eq!(d.chosen().len() + d.marked.len(), 1);
    fs::remove_dir_all(root).unwrap();
}
