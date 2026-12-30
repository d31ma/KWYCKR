use cohesion_scan::{FileTree, TextFiles};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

type TestResult = Result<(), Box<dyn Error>>;

struct SampleTree;

impl SampleTree {
    const FILES: usize = 200;

    fn folder(name: &str) -> Result<PathBuf, Box<dyn Error>> {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::create_dir_all(&folder)?;
        Ok(folder)
    }

    fn numbered(name: &str) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let folder = Self::folder(name)?;
        let mut paths = Vec::new();
        for number in 0..Self::FILES {
            let path = folder.join(format!("{number}.txt"));
            fs::write(&path, number.to_string())?;
            paths.push(path);
        }
        Ok(paths)
    }
}

#[test]
fn many_files_are_read_in_the_order_of_the_list() -> TestResult {
    let paths = SampleTree::numbered("read-order")?;
    let expected: Vec<String> = (0..SampleTree::FILES)
        .map(|number| number.to_string())
        .collect();
    assert_eq!(TextFiles::read(&paths)?, expected);
    Ok(())
}

#[test]
fn an_empty_list_reads_nothing() -> TestResult {
    assert!(TextFiles::read(&[])?.is_empty());
    Ok(())
}

#[test]
fn a_file_that_cannot_be_read_is_named() -> TestResult {
    let mut paths = SampleTree::numbered("read-missing")?;
    paths.push(SampleTree::folder("read-missing")?.join("absent.txt"));
    let error = TextFiles::read(&paths).err().ok_or("the read passed")?;
    assert!(error.to_string().contains("absent.txt"), "{error}");
    Ok(())
}

#[test]
fn a_file_that_is_not_text_is_read_only_by_the_lossy_reader() -> TestResult {
    let path = SampleTree::folder("read-bytes")?.join("image.bin");
    fs::write(&path, [b'a', 0xff, b'b'])?;
    let paths = [path];
    assert!(TextFiles::read(&paths).is_err());
    assert_eq!(TextFiles::read_lossy(&paths)?, ["a\u{fffd}b"]);
    Ok(())
}

#[test]
fn a_tree_lists_the_files_of_every_folder_in_order() -> TestResult {
    let root = SampleTree::folder("tree")?;
    let inner = SampleTree::folder("tree/inner/deep")?;
    fs::write(root.join("b.txt"), "b")?;
    fs::write(root.join("a.txt"), "a")?;
    fs::write(inner.join("c.txt"), "c")?;
    assert_eq!(
        FileTree::files(&root)?,
        [root.join("a.txt"), root.join("b.txt"), inner.join("c.txt")]
    );
    Ok(())
}
